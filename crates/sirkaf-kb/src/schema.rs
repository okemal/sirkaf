//! YAML 1.2 frontmatter schema, pack manifest contract, and SQLite + FTS5
//! shadow-column DDL for Sirkaf knowledge packs.

use core::fmt;
use ed25519_dalek::VerifyingKey;
use rusqlite::Connection;
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use sirkaf_safety::IsoDateUtc;

/// Monotonic SQLite knowledge-pack schema version.
pub const KB_SCHEMA_VERSION: u32 = 1;

/// Restricted upstream domains whose content is CC BY-NC-ND or all-rights-reserved
/// and MUST NEVER be committed with `content_mode: verbatim_open`.
const RESTRICTED_VERBATIM_HOSTS: &[&str] = &[
    "wpath.org",
    "transcare.ucsf.edu",
    "transfemscience.org",
    "diyhrt.wiki",
    "diyhrt.market",
];

/// SQLite + FTS5 schema pairing verbatim `UNINDEXED` display columns with
/// pure-Rust locale-normalized shadow columns (`title_norm`, `body_norm`).
pub const SCHEMA_V1_SQL: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS kb_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    schema_version INTEGER NOT NULL,
    pack_version INTEGER NOT NULL,
    created_utc TEXT NOT NULL,
    doc_count INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS kb_documents (
    doc_id TEXT PRIMARY KEY NOT NULL,
    jurisdiction TEXT NOT NULL,
    language TEXT NOT NULL,
    evidence_tier TEXT NOT NULL,
    content_mode TEXT NOT NULL,
    license TEXT NOT NULL,
    source_citation TEXT NOT NULL,
    source_url TEXT NOT NULL,
    last_verified TEXT NOT NULL,
    review_cycle_days INTEGER NOT NULL,
    title_verbatim TEXT NOT NULL,
    body_verbatim TEXT NOT NULL,
    title_norm TEXT NOT NULL,
    body_norm TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_kb_documents_scope
    ON kb_documents (jurisdiction, language, evidence_tier);

CREATE VIRTUAL TABLE IF NOT EXISTS kb_fts USING fts5(
    doc_id UNINDEXED,
    jurisdiction UNINDEXED,
    language UNINDEXED,
    title_verbatim UNINDEXED,
    body_verbatim UNINDEXED,
    title_norm,
    body_norm,
    tokenize = 'unicode61 remove_diacritics 2'
);
"#;

/// Canonical BCP-47 content language tags supported in Sirkaf Alpha.
///
/// Note: Kurmanji (`kmr`) search normalization also folds Sorani (`ckb`) script
/// variants, while Arabic (`ar`) is a language tag—distinct from ISO-3166-1
/// country code `AR` (Argentina) in [`Jurisdiction`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bcp47Language {
    En,
    Tr,
    Kmr,
    Ar,
}

impl Bcp47Language {
    /// Returns the lowercase BCP-47 tag string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Tr => "tr",
            Self::Kmr => "kmr",
            Self::Ar => "ar",
        }
    }
}

/// Validated ISO-3166-1 alpha-2 country code (e.g., `TR`, `DE`, `AR`) or `GLOBAL`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Jurisdiction(String);

impl Jurisdiction {
    /// Parses and validates a jurisdiction code (`GLOBAL` or two uppercase ASCII letters).
    pub fn parse(raw: &str) -> Result<Self, KbSchemaError> {
        if raw == "GLOBAL" {
            return Ok(Self(raw.to_owned()));
        }
        let bytes = raw.as_bytes();
        if bytes.len() == 2 && bytes[0].is_ascii_uppercase() && bytes[1].is_ascii_uppercase() {
            return Ok(Self(raw.to_owned()));
        }
        Err(KbSchemaError::InvalidJurisdiction(raw.to_owned()))
    }

    /// Returns the canonical uppercase jurisdiction string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Serialize for Jurisdiction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Jurisdiction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(de::Error::custom)
    }
}

/// Evidence classification tier displayed beside every retrieved passage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceTier {
    #[serde(rename = "tier_1_clinical")]
    Tier1Clinical,
    #[serde(rename = "tier_2_specialist")]
    Tier2Specialist,
    #[serde(rename = "tier_3_harm_reduction")]
    Tier3HarmReduction,
}

impl EvidenceTier {
    /// Returns the canonical wire/SQLite string representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tier1Clinical => "tier_1_clinical",
            Self::Tier2Specialist => "tier_2_specialist",
            Self::Tier3HarmReduction => "tier_3_harm_reduction",
        }
    }
}

/// Per-document authoring mode enforcing upstream copyright boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContentMode {
    #[serde(rename = "verbatim_open")]
    VerbatimOpen,
    #[serde(rename = "cited_summary")]
    CitedSummary,
}

impl ContentMode {
    /// Returns the canonical wire/SQLite string representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VerbatimOpen => "verbatim_open",
            Self::CitedSummary => "cited_summary",
        }
    }
}

/// Mandatory YAML 1.2 frontmatter schema for every Markdown knowledge entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KbFrontmatter {
    pub doc_id: String,
    pub jurisdiction: Jurisdiction,
    pub language: Bcp47Language,
    pub evidence_tier: EvidenceTier,
    pub content_mode: ContentMode,
    pub license: String,
    pub source_citation: String,
    pub source_url: String,
    pub last_verified: IsoDateUtc,
    pub review_cycle_days: u16,
}

/// Validation errors for knowledge-base YAML frontmatter and copyright policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KbSchemaError {
    InvalidDocId(String),
    InvalidJurisdiction(String),
    EmptyField(&'static str),
    InvalidReviewCycleDays(u16),
    NonHttpsSourceUrl(String),
    RestrictedLicenseForVerbatim { license: String },
    RestrictedHostForVerbatim { host: String },
}

impl fmt::Display for KbSchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDocId(id) => {
                write!(
                    f,
                    "invalid doc_id `{id}`: expected non-empty ASCII [a-z0-9-]"
                )
            }
            Self::InvalidJurisdiction(j) => write!(
                f,
                "invalid jurisdiction `{j}`: expected `GLOBAL` or uppercase ISO-3166-1 alpha-2"
            ),
            Self::EmptyField(field) => write!(f, "frontmatter field `{field}` must not be empty"),
            Self::InvalidReviewCycleDays(d) => {
                write!(f, "review_cycle_days `{d}` must be in range 1..=3650")
            }
            Self::NonHttpsSourceUrl(url) => {
                write!(f, "source_url `{url}` must start with `https://`")
            }
            Self::RestrictedLicenseForVerbatim { license } => write!(
                f,
                "license `{license}` is incompatible with `content_mode: verbatim_open`"
            ),
            Self::RestrictedHostForVerbatim { host } => write!(
                f,
                "restricted upstream host `{host}` forbids `content_mode: verbatim_open` without written permission"
            ),
        }
    }
}

impl std::error::Error for KbSchemaError {}

impl KbFrontmatter {
    /// Validates structural fields and enforces per-document copyright policy
    /// (`AGENTS.md` §1.3).
    pub fn validate_policy(&self) -> Result<(), KbSchemaError> {
        if self.doc_id.is_empty()
            || !self
                .doc_id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(KbSchemaError::InvalidDocId(self.doc_id.clone()));
        }

        if self.license.trim().is_empty() {
            return Err(KbSchemaError::EmptyField("license"));
        }
        if self.source_citation.trim().is_empty() {
            return Err(KbSchemaError::EmptyField("source_citation"));
        }
        if !(1..=3650).contains(&self.review_cycle_days) {
            return Err(KbSchemaError::InvalidReviewCycleDays(
                self.review_cycle_days,
            ));
        }

        let after_scheme = self
            .source_url
            .strip_prefix("https://")
            .ok_or_else(|| KbSchemaError::NonHttpsSourceUrl(self.source_url.clone()))?;
        let host = after_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if host.is_empty() {
            return Err(KbSchemaError::NonHttpsSourceUrl(self.source_url.clone()));
        }

        if self.content_mode == ContentMode::VerbatimOpen {
            let lic_upper = self.license.to_ascii_uppercase();
            if lic_upper.contains("NC")
                || lic_upper.contains("ND")
                || lic_upper.contains("ALL-RIGHTS-RESERVED")
                || lic_upper.contains("ALL RIGHTS RESERVED")
                || lic_upper.contains("PROPRIETARY")
            {
                return Err(KbSchemaError::RestrictedLicenseForVerbatim {
                    license: self.license.clone(),
                });
            }
            for &restricted in RESTRICTED_VERBATIM_HOSTS {
                if host == restricted || host.ends_with(&format!(".{restricted}")) {
                    return Err(KbSchemaError::RestrictedHostForVerbatim { host });
                }
            }
        }

        Ok(())
    }
}

/// Signed pack manifest metadata supporting monotonic anti-rollback checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    pub pack_version: u64,
    pub schema_version: u32,
    pub created_utc: IsoDateUtc,
    pub doc_count: u32,
    pub pack_sha256_hex: String,
    pub ed25519_signature_hex: String,
}

impl PackManifest {
    /// Parses a JSON manifest strictly rejecting unknown fields.
    pub fn from_json(raw: &str) -> Result<Self, KbError> {
        serde_json::from_str(raw).map_err(KbError::ManifestJson)
    }

    /// Serializes the manifest to deterministic compact JSON.
    pub fn to_json(&self) -> Result<String, KbError> {
        serde_json::to_string(self).map_err(KbError::ManifestJson)
    }
}

/// Caller-supplied Ed25519 verifying key configuration.
///
/// Parameterized so CI/agent tamper tests inject ephemeral test keys while
/// production pinned keys require explicit human approval (`AGENTS.md` Stop Gate #2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifierKeyConfig {
    pub verifying_key_bytes: [u8; 32],
}

impl VerifierKeyConfig {
    /// Validates and constructs an `ed25519_dalek::VerifyingKey`.
    pub fn verifying_key(&self) -> Result<VerifyingKey, KbError> {
        VerifyingKey::from_bytes(&self.verifying_key_bytes)
            .map_err(|_| KbError::InvalidVerifyingKey)
    }
}

/// Errors produced by `sirkaf-kb` storage, verification, and cryptographic routines.
#[derive(Debug)]
pub enum KbError {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    Schema(KbSchemaError),
    ManifestJson(serde_json::Error),
    InvalidVerifyingKey,
    InvalidHexEncoding,
    SchemaVersionMismatch { expected: u32, actual: u32 },
    RollbackRejected { candidate: u64, active: u64 },
    DigestMismatch,
    SignatureVerificationFailed,
    ManifestSqliteMismatch,
    CorruptMetadata,
}

impl fmt::Display for KbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(err) => write!(f, "sqlite error: {err}"),
            Self::Io(err) => write!(f, "i/o error: {err}"),
            Self::Schema(err) => write!(f, "schema error: {err}"),
            Self::ManifestJson(err) => write!(f, "manifest json error: {err}"),
            Self::InvalidVerifyingKey => write!(f, "invalid Ed25519 verifying key bytes"),
            Self::InvalidHexEncoding => write!(f, "invalid hexadecimal encoding"),
            Self::SchemaVersionMismatch { expected, actual } => {
                write!(
                    f,
                    "schema version mismatch: expected {expected}, got {actual}"
                )
            }
            Self::RollbackRejected { candidate, active } => write!(
                f,
                "anti-rollback rejected pack_version {candidate} (active version: {active})"
            ),
            Self::DigestMismatch => write!(f, "SHA-256 pack digest mismatch"),
            Self::SignatureVerificationFailed => {
                write!(f, "Ed25519 manifest signature verification failed")
            }
            Self::ManifestSqliteMismatch => {
                write!(
                    f,
                    "manifest metadata does not match internal SQLite kb_meta"
                )
            }
            Self::CorruptMetadata => write!(f, "corrupt metadata row inside SQLite knowledge pack"),
        }
    }
}

impl std::error::Error for KbError {}

impl From<rusqlite::Error> for KbError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<std::io::Error> for KbError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<KbSchemaError> for KbError {
    fn from(value: KbSchemaError) -> Self {
        Self::Schema(value)
    }
}

/// Initializes the Sirkaf V1 SQLite + FTS5 normalized shadow-column schema.
pub fn initialize_schema(conn: &Connection) -> Result<(), KbError> {
    conn.execute_batch(SCHEMA_V1_SQL)?;
    Ok(())
}

/// Computes the raw 32-byte SHA-256 digest of a byte slice.
#[must_use]
pub fn compute_sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0_u8; 32];
    out.copy_from_slice(&digest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    fn sample_frontmatter() -> KbFrontmatter {
        KbFrontmatter {
            doc_id: "law-tr-tmk40-001".to_owned(),
            jurisdiction: Jurisdiction::parse("TR").unwrap(),
            language: Bcp47Language::Tr,
            evidence_tier: EvidenceTier::Tier1Clinical,
            content_mode: ContentMode::VerbatimOpen,
            license: "Public-Domain-Statute".to_owned(),
            source_citation: "4721 sayili TMK Madde 40 (RG 24607)".to_owned(),
            source_url: "https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721".to_owned(),
            last_verified: IsoDateUtc::parse("2026-12-16").unwrap(),
            review_cycle_days: 180,
        }
    }

    #[test]
    fn bundled_sqlite_fts5_schema_initializes_and_scores_negative_bm25() {
        let conn = Connection::open_in_memory().unwrap();
        initialize_schema(&conn).unwrap();

        conn.execute(
            "INSERT INTO kb_documents (
                doc_id, jurisdiction, language, evidence_tier, content_mode,
                license, source_citation, source_url, last_verified, review_cycle_days,
                title_verbatim, body_verbatim, title_norm, body_norm
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            rusqlite::params![
                "law-tr-tmk40-001",
                "TR",
                "tr",
                "tier_1_clinical",
                "verbatim_open",
                "Public-Domain-Statute",
                "TMK Madde 40",
                "https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721",
                "2026-12-16",
                180,
                "Türk Medeni Kanunu Madde 40",
                "Cinsiyet değişikliği izni için başvuru koşulları.",
                "turk medeni kanunu madde 40",
                "cinsiyet degisikligi izni icin basvuru kosullari",
            ],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO kb_fts (
                doc_id, jurisdiction, language, title_verbatim, body_verbatim,
                title_norm, body_norm
            ) SELECT doc_id, jurisdiction, language, title_verbatim, body_verbatim,
                     title_norm, body_norm FROM kb_documents",
            [],
        )
        .unwrap();

        // Add a second unrelated row so the searched term's DF < 50% and bm25 is strictly negative.
        conn.execute(
            "INSERT INTO kb_fts (
                doc_id, jurisdiction, language, title_verbatim, body_verbatim,
                title_norm, body_norm
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                "hr-global-sterile-001",
                "GLOBAL",
                "en",
                "Sterile Technique Overview",
                "General aseptic hand hygiene reference.",
                "sterile technique overview",
                "general aseptic hand hygiene reference",
            ],
        )
        .unwrap();

        let (doc_id, score): (String, f64) = conn
            .query_row(
                "SELECT doc_id, bm25(kb_fts, 5.0, 1.0)
                 FROM kb_fts
                 WHERE kb_fts MATCH '\"madde\" OR \"cinsiyet\"'
                 ORDER BY bm25(kb_fts, 5.0, 1.0) ASC
                 LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();

        assert_eq!(doc_id, "law-tr-tmk40-001");
        assert!(
            score < 0.0,
            "expected negative FTS5 bm25 score, got {score}"
        );
    }

    #[test]
    fn frontmatter_policy_blocks_restricted_verbatim_and_http_urls() {
        let valid = sample_frontmatter();
        assert!(valid.validate_policy().is_ok());

        let mut nc_nd = valid.clone();
        nc_nd.license = "CC-BY-NC-ND-4.0".to_owned();
        assert!(matches!(
            nc_nd.validate_policy(),
            Err(KbSchemaError::RestrictedLicenseForVerbatim { .. })
        ));

        let mut tfs_verbatim = valid.clone();
        tfs_verbatim.license = "CC-BY-SA-4.0".to_owned();
        tfs_verbatim.source_url =
            "https://transfemscience.org/articles/e2-equivalent-doses/".to_owned();
        assert!(matches!(
            tfs_verbatim.validate_policy(),
            Err(KbSchemaError::RestrictedHostForVerbatim { .. })
        ));

        // Cited summary referencing a restricted upstream source under CC-BY-SA-4.0 is permitted.
        tfs_verbatim.content_mode = ContentMode::CitedSummary;
        assert!(tfs_verbatim.validate_policy().is_ok());

        let mut cleartext = valid;
        cleartext.source_url = "http://example.org/doc".to_owned();
        assert!(matches!(
            cleartext.validate_policy(),
            Err(KbSchemaError::NonHttpsSourceUrl(_))
        ));
    }

    #[test]
    fn jurisdiction_ar_is_distinct_from_arabic_language_tag() {
        let argentina = Jurisdiction::parse("AR").unwrap();
        assert_eq!(argentina.as_str(), "AR");
        assert_eq!(Bcp47Language::Ar.as_str(), "ar");
        assert!(Jurisdiction::parse("ar").is_err());
        assert!(Jurisdiction::parse("GLOBAL").is_ok());
    }

    #[test]
    fn caller_injected_ed25519_key_and_sha256_work() {
        let signing = SigningKey::from_bytes(&[7_u8; 32]);
        let cfg = VerifierKeyConfig {
            verifying_key_bytes: signing.verifying_key().to_bytes(),
        };
        assert_eq!(cfg.verifying_key().unwrap(), signing.verifying_key());

        let empty_digest = compute_sha256_bytes(b"");
        // Known SHA-256("") prefix: e3b0c442...
        assert_eq!(empty_digest[0], 0xe3);
        assert_eq!(empty_digest[1], 0xb0);
        assert_eq!(empty_digest[2], 0xc4);
        assert_eq!(empty_digest[3], 0x42);

        let manifest = PackManifest {
            pack_version: 1,
            schema_version: KB_SCHEMA_VERSION,
            created_utc: IsoDateUtc::parse("2026-12-16").unwrap(),
            doc_count: 1,
            pack_sha256_hex: "0".repeat(64),
            ed25519_signature_hex: "a".repeat(128),
        };
        let encoded = manifest.to_json().unwrap();
        let decoded = PackManifest::from_json(&encoded).unwrap();
        assert_eq!(decoded, manifest);
    }
}
