//! Synchronous offline knowledge-pack opening, verified atomic import, and
//! TTL-aware multilingual FTS5 search orchestration.

use core::fmt;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use sirkaf_kb::{
    install_verified_pack_atomic, verifier_key_from_hex, Bcp47Language, Jurisdiction, KbError,
    KbStore, PackManifest, SearchQuery,
};
use sirkaf_safety::{IsoDateUtc, TtlStatus};

/// Metadata snapshot of an installed or opened knowledge pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflinePackInfo {
    pub schema_version: u32,
    pub pack_version: u64,
    pub created_utc: String,
    pub doc_count: u32,
}

/// Parameters for one offline FTS5 knowledge-pack search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineSearchQuery {
    pub text: String,
    pub today_utc: String,
    pub jurisdiction: Option<String>,
    pub language: Option<String>,
    pub limit: u32,
}

/// Flattened search hit returned to UI/FFI consumers.
#[derive(Debug, Clone, PartialEq)]
pub struct OfflineSearchHit {
    pub doc_id: String,
    pub jurisdiction: String,
    pub language: String,
    pub evidence_tier: String,
    pub content_mode: String,
    pub license: String,
    pub source_citation: String,
    pub source_url: String,
    pub last_verified: String,
    pub review_cycle_days: u16,
    pub title: String,
    pub body: String,
    pub ttl_status: TtlStatus,
    pub term_coverage: f64,
    pub title_coverage: f64,
    pub rag_eligible: bool,
}

/// Complete offline search outcome including composite confidence gate state.
#[derive(Debug, Clone, PartialEq)]
pub struct OfflineSearchOutcome {
    pub hits: Vec<OfflineSearchHit>,
    pub rag_confidence_passed: bool,
}

/// Errors produced by offline pack orchestration.
#[derive(Debug)]
pub enum OfflineError {
    Kb(KbError),
    InvalidArgument {
        field: &'static str,
        message: String,
    },
    LockPoisoned,
}

impl fmt::Display for OfflineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kb(err) => write!(f, "{err}"),
            Self::InvalidArgument { field, message } => {
                write!(f, "invalid `{field}`: {message}")
            }
            Self::LockPoisoned => write!(f, "offline pack handle lock was poisoned"),
        }
    }
}

impl std::error::Error for OfflineError {}

impl OfflineError {
    /// Returns `true` when the failure is a pack/manifest cryptographic or
    /// policy verification rejection rather than an infrastructure error.
    #[must_use]
    pub fn is_verification_failure(&self) -> bool {
        matches!(
            self,
            Self::Kb(
                KbError::SignatureVerificationFailed
                    | KbError::DigestMismatch
                    | KbError::RollbackRejected { .. }
                    | KbError::SchemaVersionMismatch { .. }
                    | KbError::ManifestSqliteMismatch
                    | KbError::ManifestJson(_)
                    | KbError::InvalidVerifyingKey
                    | KbError::InvalidHexEncoding
                    | KbError::Schema(_)
            )
        )
    }

    /// Returns `true` when the failure is an explicit filesystem I/O error.
    #[must_use]
    pub fn is_io_error(&self) -> bool {
        matches!(self, Self::Kb(KbError::Io(_)))
    }
}

impl From<KbError> for OfflineError {
    fn from(value: KbError) -> Self {
        Self::Kb(value)
    }
}

/// Read-only handle to an opened knowledge pack, safe to share behind a mutex.
pub struct OfflinePack {
    store: Mutex<KbStore>,
    info: OfflinePackInfo,
}

impl OfflinePack {
    /// Opens an on-disk `.pack` read-only and validates its schema metadata.
    pub fn open(pack_path: &Path) -> Result<Self, OfflineError> {
        if !pack_path.is_file() {
            return Err(OfflineError::Kb(KbError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("knowledge pack not found at {}", pack_path.display()),
            ))));
        }
        let store = KbStore::open_readonly(pack_path)?;
        let meta = store.pack_meta();
        let info = OfflinePackInfo {
            schema_version: meta.schema_version,
            pack_version: meta.pack_version,
            created_utc: meta.created_utc.to_string(),
            doc_count: meta.doc_count,
        };
        Ok(Self {
            store: Mutex::new(store),
            info,
        })
    }

    /// Returns the verified pack metadata captured at open time.
    #[must_use]
    pub fn info(&self) -> &OfflinePackInfo {
        &self.info
    }

    /// Executes a deterministic FTS5 search with explicit-date TTL checks,
    /// locale filters, and composite BM25/term-coverage confidence gating.
    pub fn search(&self, query: &OfflineSearchQuery) -> Result<OfflineSearchOutcome, OfflineError> {
        let today_utc =
            IsoDateUtc::parse(&query.today_utc).map_err(|_| OfflineError::InvalidArgument {
                field: "today_utc",
                message: "expected strict YYYY-MM-DD Gregorian UTC date".to_owned(),
            })?;

        let jurisdiction_filter = match query.jurisdiction.as_deref() {
            Some(raw) => {
                Some(
                    Jurisdiction::parse(raw).map_err(|_| OfflineError::InvalidArgument {
                        field: "jurisdiction",
                        message: "expected `GLOBAL` or uppercase ISO-3166-1 alpha-2".to_owned(),
                    })?,
                )
            }
            None => None,
        };

        let language_filter = match query.language.as_deref() {
            Some("en") => Some(Bcp47Language::En),
            Some("tr") => Some(Bcp47Language::Tr),
            Some("kmr") => Some(Bcp47Language::Kmr),
            Some("ar") => Some(Bcp47Language::Ar),
            Some(_) => {
                return Err(OfflineError::InvalidArgument {
                    field: "language",
                    message: "expected one of `en`, `tr`, `kmr`, `ar`".to_owned(),
                })
            }
            None => None,
        };

        let limit = usize::try_from(query.limit).unwrap_or(usize::MAX);
        let mut kb_query = SearchQuery::new(query.text.clone(), today_utc);
        kb_query.jurisdiction_filter = jurisdiction_filter;
        kb_query.language_filter = language_filter;
        kb_query.limit = limit;

        let store = self.store.lock().map_err(|_| OfflineError::LockPoisoned)?;
        let outcome = store.search(&kb_query)?;

        let hits = outcome
            .hits
            .into_iter()
            .map(|hit| OfflineSearchHit {
                doc_id: hit.doc_id,
                jurisdiction: hit.jurisdiction.as_str().to_owned(),
                language: hit.language.as_str().to_owned(),
                evidence_tier: hit.evidence_tier.as_str().to_owned(),
                content_mode: hit.content_mode.as_str().to_owned(),
                license: hit.license,
                source_citation: hit.source_citation,
                source_url: hit.source_url,
                last_verified: hit.last_verified.to_string(),
                review_cycle_days: hit.review_cycle_days,
                title: hit.title_verbatim,
                body: hit.body_verbatim,
                ttl_status: hit.ttl_status,
                term_coverage: hit.term_coverage,
                title_coverage: hit.title_coverage,
                rag_eligible: hit.rag_eligible,
            })
            .collect();

        Ok(OfflineSearchOutcome {
            hits,
            rag_confidence_passed: outcome.rag_confidence_passed,
        })
    }
}

/// Hard fail-fast ceiling for candidate `.pack` files passed to
/// [`import_verified_pack_files`].
///
/// The legitimate seed-pack budget is `<= 15 MB` (enforced by
/// `scripts/verify-android.sh`); 64 MB is a deliberately generous ceiling
/// that still blocks memory-exhaustion denial-of-service on 2–3 GB RAM
/// legacy devices (a user tricked into importing a multi-gigabyte file would
/// otherwise hang or OOM-crash during the unbounded `fs::read`).
pub const MAX_PACK_IMPORT_BYTES: u64 = 64 * 1024 * 1024;

/// Hard fail-fast ceiling for candidate manifest JSON files. Manifests are
/// tiny canonical documents; 64 KB is orders of magnitude above any
/// legitimate size and blocks staged-copy or read-to-string DoS abuse.
pub const MAX_MANIFEST_IMPORT_BYTES: u64 = 64 * 1024;

/// Reads a `.pack` and its signed JSON manifest, verifies Ed25519 signature,
/// SHA-256 digest, schema version, and monotonic `pack_version` against
/// `active_version`, then atomically swaps the verified pack into `dest_dir`.
///
/// Both candidate files are size-checked against
/// [`MAX_PACK_IMPORT_BYTES`] / [`MAX_MANIFEST_IMPORT_BYTES`] via filesystem
/// metadata *before* any byte is read into memory (fail-fast DoS guard).
pub fn import_verified_pack_files(
    pack_path: &Path,
    manifest_path: &Path,
    pubkey_hex: &str,
    active_version: Option<u64>,
    dest_dir: &Path,
    active_filename: &str,
) -> Result<OfflinePackInfo, OfflineError> {
    if active_filename.is_empty()
        || active_filename == "."
        || active_filename == ".."
        || !active_filename
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(OfflineError::InvalidArgument {
            field: "active_filename",
            message: "expected a bare ASCII filename without path separators".to_owned(),
        });
    }

    // Memory-exhaustion guards: reject oversized candidates before reading.
    let pack_len = fs::metadata(pack_path).map_err(KbError::Io)?.len();
    if pack_len > MAX_PACK_IMPORT_BYTES {
        return Err(OfflineError::InvalidArgument {
            field: "pack_path",
            message: format!(
                "candidate pack is {pack_len} bytes, above the {MAX_PACK_IMPORT_BYTES}-byte import ceiling (memory-exhaustion guard)"
            ),
        });
    }
    let manifest_len = fs::metadata(manifest_path).map_err(KbError::Io)?.len();
    if manifest_len > MAX_MANIFEST_IMPORT_BYTES {
        return Err(OfflineError::InvalidArgument {
            field: "manifest_path",
            message: format!(
                "candidate manifest is {manifest_len} bytes, above the {MAX_MANIFEST_IMPORT_BYTES}-byte import ceiling (memory-exhaustion guard)"
            ),
        });
    }

    let pack_bytes = fs::read(pack_path).map_err(KbError::Io)?;
    let manifest_raw = fs::read_to_string(manifest_path).map_err(KbError::Io)?;
    let manifest = PackManifest::from_json(&manifest_raw)?;
    let key_cfg = verifier_key_from_hex(pubkey_hex)?;

    let installed = install_verified_pack_atomic(
        &pack_bytes,
        &manifest,
        key_cfg,
        active_version,
        dest_dir,
        active_filename,
    )?;

    let pack = OfflinePack::open(&installed)?;
    Ok(pack.info().clone())
}
