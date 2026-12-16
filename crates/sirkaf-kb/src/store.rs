//! Atomic verified pack installation, read-only SQLite+FTS5 snapshot reader,
//! staleness/clock-skew TTL filtering, and composite BM25 + term-coverage search.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, OpenFlags};
use sirkaf_safety::{evaluate_ttl, IsoDateUtc, TtlStatus};

use crate::crypto::verify_pack_and_manifest;
use crate::normalize::{build_safe_fts5_or_query, normalize_for_fts};
use crate::schema::{
    initialize_schema, Bcp47Language, ContentMode, EvidenceTier, Jurisdiction, KbError,
    KbFrontmatter, PackManifest, VerifierKeyConfig, KB_SCHEMA_VERSION,
};

/// Parsed, policy-validated source document ready for deterministic `.pack` compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackSourceEntry {
    pub frontmatter: KbFrontmatter,
    pub title_verbatim: String,
    pub body_verbatim: String,
}

/// Compiles a deterministic, byte-reproducible SQLite+FTS5 `.pack` file in
/// strict `BTreeMap` `doc_id` order (`page_size=4096`, `journal_mode=DELETE`,
/// `secure_delete=ON`, FTS5 `optimize`, `VACUUM`).
pub fn compile_pack_bytes_deterministic(
    entries: &BTreeMap<String, PackSourceEntry>,
    pack_version: u64,
    created_utc: IsoDateUtc,
) -> Result<Vec<u8>, KbError> {
    if pack_version == 0 {
        return Err(KbError::RollbackRejected {
            candidate: 0,
            active: 0,
        });
    }
    let pack_version_i64 = i64::try_from(pack_version).map_err(|_| KbError::CorruptMetadata)?;
    let doc_count = u32::try_from(entries.len()).map_err(|_| KbError::CorruptMetadata)?;

    // Build inside an isolated temporary file so SQLite VACUUM writes a clean,
    // reproducible single-file image with zero WAL/SHM artifacts. The counter
    // keeps concurrent in-process compilations from colliding on the same dir.
    static COMPILE_COUNTER: AtomicU64 = AtomicU64::new(0);
    let compile_id = COMPILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_dir = std::env::temp_dir().join(format!(
        "sirkaf_compile_{}_{}_{}_{}",
        std::process::id(),
        compile_id,
        pack_version,
        entries.len()
    ));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir)?;
    let tmp_db = tmp_dir.join("compiled.pack");

    let build_res = (|| -> Result<Vec<u8>, KbError> {
        {
            let conn = Connection::open(&tmp_db)?;
            conn.execute_batch(
                "PRAGMA page_size = 4096;
                 PRAGMA journal_mode = DELETE;
                 PRAGMA secure_delete = ON;
                 PRAGMA synchronous = FULL;
                 PRAGMA temp_store = MEMORY;",
            )?;
            initialize_schema(&conn)?;

            {
                let mut doc_stmt = conn.prepare(
                    "INSERT INTO kb_documents (
                        doc_id, jurisdiction, language, evidence_tier, content_mode,
                        license, source_citation, source_url, last_verified, review_cycle_days,
                        title_verbatim, body_verbatim, title_norm, body_norm
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                )?;
                let mut fts_stmt = conn.prepare(
                    "INSERT INTO kb_fts (
                        doc_id, jurisdiction, language, title_verbatim, body_verbatim,
                        title_norm, body_norm
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                )?;

                for (doc_id, entry) in entries {
                    entry.frontmatter.validate_policy()?;
                    let fm = &entry.frontmatter;
                    let title_norm = normalize_for_fts(&entry.title_verbatim);
                    let body_norm = normalize_for_fts(&entry.body_verbatim);
                    let last_verified_str = fm.last_verified.to_string();

                    doc_stmt.execute(rusqlite::params![
                        doc_id,
                        fm.jurisdiction.as_str(),
                        fm.language.as_str(),
                        fm.evidence_tier.as_str(),
                        fm.content_mode.as_str(),
                        fm.license,
                        fm.source_citation,
                        fm.source_url,
                        last_verified_str,
                        fm.review_cycle_days,
                        entry.title_verbatim,
                        entry.body_verbatim,
                        title_norm,
                        body_norm,
                    ])?;

                    fts_stmt.execute(rusqlite::params![
                        doc_id,
                        fm.jurisdiction.as_str(),
                        fm.language.as_str(),
                        entry.title_verbatim,
                        entry.body_verbatim,
                        title_norm,
                        body_norm,
                    ])?;
                }
            }

            conn.execute(
                "INSERT INTO kb_meta (id, schema_version, pack_version, created_utc, doc_count)
                 VALUES (1, ?1, ?2, ?3, ?4)",
                rusqlite::params![
                    KB_SCHEMA_VERSION,
                    pack_version_i64,
                    created_utc.to_string(),
                    doc_count
                ],
            )?;

            conn.execute_batch("INSERT INTO kb_fts(kb_fts) VALUES('optimize'); VACUUM;")?;
        }

        let bytes = fs::read(&tmp_db)?;
        Ok(bytes)
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    build_res
}

/// Default minimum fraction of unique normalized query tokens that must appear
/// in a hit before it can pass the AI RAG confidence gate (`>= 50%`).
pub const DEFAULT_MIN_TERM_COVERAGE: f64 = 0.50;

/// Default minimum normalized `|bm25()| / N` threshold for calibrated RAG gating.
pub const DEFAULT_MIN_BM25_PER_TOKEN: f64 = 0.25;

/// Metadata read from `kb_meta` inside an active read-only `.pack` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackMeta {
    pub schema_version: u32,
    pub pack_version: u64,
    pub created_utc: IsoDateUtc,
    pub doc_count: u32,
}

/// Parameters for searching a read-only Sirkaf `.pack` snapshot.
#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub raw_query: String,
    pub jurisdiction_filter: Option<Jurisdiction>,
    pub language_filter: Option<Bcp47Language>,
    pub today_utc: IsoDateUtc,
    pub limit: usize,
    pub min_term_coverage: f64,
    pub min_bm25_per_token: f64,
}

impl SearchQuery {
    /// Creates a search query with Sirkaf's default confidence thresholds.
    #[must_use]
    pub fn new(raw_query: impl Into<String>, today_utc: IsoDateUtc) -> Self {
        Self {
            raw_query: raw_query.into(),
            jurisdiction_filter: None,
            language_filter: None,
            today_utc,
            limit: 10,
            min_term_coverage: DEFAULT_MIN_TERM_COVERAGE,
            min_bm25_per_token: DEFAULT_MIN_BM25_PER_TOKEN,
        }
    }
}

/// Single ranked document hit returned by `KbStore::search`.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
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
    pub title_verbatim: String,
    pub body_verbatim: String,
    pub ttl_status: TtlStatus,
    /// Raw SQLite FTS5 `bm25()` score (negative; more negative = stronger match).
    pub raw_bm25: f64,
    /// Fraction of query tokens matched in `title_norm` or `body_norm` (`0.0..=1.0`).
    pub term_coverage: f64,
    /// Fraction of query tokens matched directly in `title_norm`.
    pub title_coverage: f64,
    /// `true` iff fresh (`TtlStatus::Fresh`), `term_coverage >= min_term_coverage`,
    /// and passes either calibrated `|bm25|/N` or title-match IDF-floor grace.
    pub rag_eligible: bool,
}

/// Complete search outcome separating offline display hits from RAG-eligible hits.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchOutcome {
    pub hits: Vec<SearchHit>,
    pub rag_confidence_passed: bool,
}

/// Verifies a `.pack` payload and its signed manifest (including anti-rollback
/// monotonicity and internal SQLite `kb_meta` cross-check), then atomically swaps
/// it into `dest_dir/active_filename`.
pub fn install_verified_pack_atomic(
    pack_bytes: &[u8],
    manifest: &PackManifest,
    key_cfg: VerifierKeyConfig,
    current_active_version: Option<u64>,
    dest_dir: &Path,
    active_filename: &str,
) -> Result<PathBuf, KbError> {
    verify_pack_and_manifest(pack_bytes, manifest, key_cfg, current_active_version)?;

    fs::create_dir_all(dest_dir)?;
    let staging_name = format!(
        ".{active_filename}.staging.v{}.pid{}",
        manifest.pack_version,
        std::process::id()
    );
    let staging_path = dest_dir.join(staging_name);
    let final_path = dest_dir.join(active_filename);

    let write_and_validate = (|| -> Result<(), KbError> {
        {
            let mut f = File::create(&staging_path)?;
            f.write_all(pack_bytes)?;
            f.sync_all()?;
        }

        // Open staging SQLite read-only and verify internal kb_meta matches manifest.
        let store = KbStore::open_readonly(&staging_path)?;
        let meta = store.pack_meta();
        if meta.schema_version != manifest.schema_version
            || meta.pack_version != manifest.pack_version
            || meta.doc_count != manifest.doc_count
        {
            return Err(KbError::ManifestSqliteMismatch);
        }
        let actual_docs: u32 =
            store
                .conn
                .query_row("SELECT COUNT(*) FROM kb_documents", [], |row| row.get(0))?;
        if actual_docs != manifest.doc_count {
            return Err(KbError::ManifestSqliteMismatch);
        }
        drop(store);

        fs::rename(&staging_path, &final_path)?;
        Ok(())
    })();

    if let Err(err) = write_and_validate {
        let _ = fs::remove_file(&staging_path);
        return Err(err);
    }

    Ok(final_path)
}

/// Read-only handle to a verified Sirkaf SQLite+FTS5 knowledge pack.
pub struct KbStore {
    conn: Connection,
    meta: PackMeta,
}

impl KbStore {
    /// Opens an already-verified `.pack` file in strict read-only mode.
    pub fn open_readonly(pack_path: &Path) -> Result<Self, KbError> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(pack_path, flags)?;
        let meta = conn.query_row(
            "SELECT schema_version, pack_version, created_utc, doc_count FROM kb_meta WHERE id = 1",
            [],
            |row| {
                let schema_version: u32 = row.get(0)?;
                let pack_version_i64: i64 = row.get(1)?;
                let created_raw: String = row.get(2)?;
                let doc_count: u32 = row.get(3)?;
                Ok((schema_version, pack_version_i64, created_raw, doc_count))
            },
        )?;

        if meta.0 != KB_SCHEMA_VERSION {
            return Err(KbError::SchemaVersionMismatch {
                expected: KB_SCHEMA_VERSION,
                actual: meta.0,
            });
        }

        let pack_version = u64::try_from(meta.1).map_err(|_| KbError::CorruptMetadata)?;
        let created_utc = IsoDateUtc::parse(&meta.2).map_err(|_| KbError::CorruptMetadata)?;
        Ok(Self {
            conn,
            meta: PackMeta {
                schema_version: meta.0,
                pack_version,
                created_utc,
                doc_count: meta.3,
            },
        })
    }

    /// Returns the verified pack metadata from `kb_meta`.
    #[must_use]
    pub fn pack_meta(&self) -> &PackMeta {
        &self.meta
    }

    /// Executes a sanitized multilingual FTS5 search with TTL clock-skew checks
    /// and composite BM25 + term-coverage confidence gating.
    pub fn search(&self, query: &SearchQuery) -> Result<SearchOutcome, KbError> {
        let safe_q = build_safe_fts5_or_query(&query.raw_query);
        if safe_q.tokens.is_empty() || query.limit == 0 {
            return Ok(SearchOutcome {
                hits: Vec::new(),
                rag_confidence_passed: false,
            });
        }

        let jur_param = query
            .jurisdiction_filter
            .as_ref()
            .map(|j| j.as_str().to_owned());
        let lang_param = query.language_filter.map(|l| l.as_str().to_owned());
        let limit_i64 = i64::try_from(query.limit).unwrap_or(100);

        let mut stmt = self.conn.prepare(
            "SELECT
                d.doc_id, d.jurisdiction, d.language, d.evidence_tier, d.content_mode,
                d.license, d.source_citation, d.source_url, d.last_verified, d.review_cycle_days,
                d.title_verbatim, d.body_verbatim, d.title_norm, d.body_norm,
                bm25(kb_fts, 5.0, 1.0) AS score
             FROM kb_fts
             JOIN kb_documents d ON d.doc_id = kb_fts.doc_id
             WHERE kb_fts MATCH ?1
               AND (?2 IS NULL OR d.jurisdiction = ?2)
               AND (?3 IS NULL OR d.language = ?3)
             ORDER BY score ASC, d.doc_id ASC
             LIMIT ?4",
        )?;

        let rows = stmt.query_map(
            rusqlite::params![safe_q.fts5_match_expr, jur_param, lang_param, limit_i64],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, u16>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                    row.get::<_, String>(12)?,
                    row.get::<_, String>(13)?,
                    row.get::<_, f64>(14)?,
                ))
            },
        )?;

        let total_tokens = safe_q.tokens.len() as f64;
        let mut hits = Vec::new();
        let mut any_rag_eligible = false;

        for row_res in rows {
            let (
                doc_id,
                jur_raw,
                lang_raw,
                tier_raw,
                mode_raw,
                license,
                source_citation,
                source_url,
                verified_raw,
                review_cycle_days,
                title_verbatim,
                body_verbatim,
                title_norm,
                body_norm,
                raw_bm25,
            ) = row_res?;

            let jurisdiction = Jurisdiction::parse(&jur_raw)?;
            let language = parse_language(&lang_raw)?;
            let evidence_tier = parse_tier(&tier_raw)?;
            let content_mode = parse_mode(&mode_raw)?;
            let last_verified =
                IsoDateUtc::parse(&verified_raw).map_err(|_| KbError::CorruptMetadata)?;
            let ttl_status = evaluate_ttl(query.today_utc, last_verified, review_cycle_days);

            let title_words: Vec<&str> = title_norm.split_whitespace().collect();
            let body_words: Vec<&str> = body_norm.split_whitespace().collect();

            let mut matched_any = 0_usize;
            let mut matched_title = 0_usize;
            for tok in &safe_q.tokens {
                let in_title = title_words.iter().any(|w| w == tok);
                let in_body = body_words.iter().any(|w| w == tok);
                if in_title {
                    matched_title += 1;
                }
                if in_title || in_body {
                    matched_any += 1;
                }
            }

            let term_coverage = (matched_any as f64) / total_tokens;
            let title_coverage = (matched_title as f64) / total_tokens;
            // SQLite FTS5 bm25() is negative; stronger matches have larger |bm25|.
            let bm25_per_token = (-raw_bm25).max(0.0) / total_tokens;

            // Composite gate: fresh TTL + >=50% coverage + (calibrated |bm25|/N OR
            // strong title-match grace when SQLite's 1e-6 IDF floor clamps high-DF terms).
            let rag_eligible = ttl_status.is_eligible_for_rag()
                && term_coverage >= query.min_term_coverage
                && (bm25_per_token >= query.min_bm25_per_token
                    || title_coverage >= query.min_term_coverage);

            if rag_eligible {
                any_rag_eligible = true;
            }

            hits.push(SearchHit {
                doc_id,
                jurisdiction,
                language,
                evidence_tier,
                content_mode,
                license,
                source_citation,
                source_url,
                last_verified,
                review_cycle_days,
                title_verbatim,
                body_verbatim,
                ttl_status,
                raw_bm25,
                term_coverage,
                title_coverage,
                rag_eligible,
            });
        }

        Ok(SearchOutcome {
            hits,
            rag_confidence_passed: any_rag_eligible,
        })
    }
}

fn parse_language(raw: &str) -> Result<Bcp47Language, KbError> {
    match raw {
        "en" => Ok(Bcp47Language::En),
        "tr" => Ok(Bcp47Language::Tr),
        "kmr" => Ok(Bcp47Language::Kmr),
        "ar" => Ok(Bcp47Language::Ar),
        _ => Err(KbError::CorruptMetadata),
    }
}

fn parse_tier(raw: &str) -> Result<EvidenceTier, KbError> {
    match raw {
        "tier_1_clinical" => Ok(EvidenceTier::Tier1Clinical),
        "tier_2_specialist" => Ok(EvidenceTier::Tier2Specialist),
        "tier_3_harm_reduction" => Ok(EvidenceTier::Tier3HarmReduction),
        _ => Err(KbError::CorruptMetadata),
    }
}

fn parse_mode(raw: &str) -> Result<ContentMode, KbError> {
    match raw {
        "verbatim_open" => Ok(ContentMode::VerbatimOpen),
        "cited_summary" => Ok(ContentMode::CitedSummary),
        _ => Err(KbError::CorruptMetadata),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::sign_pack_manifest;
    use crate::normalize::normalize_for_fts;
    use crate::schema::initialize_schema;
    use ed25519_dalek::SigningKey;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("sirkaf_kb_{prefix}_{}_{}", std::process::id(), id));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn build_sample_pack_bytes(pack_version: u64) -> (Vec<u8>, u32) {
        let dir = unique_temp_dir("build");
        let db_path = dir.join("sample.pack");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "PRAGMA page_size = 4096; PRAGMA journal_mode = DELETE; PRAGMA secure_delete = ON;",
            )
            .unwrap();
            initialize_schema(&conn).unwrap();

            let docs = [
                (
                    "law-tr-tmk40-tr",
                    "TR",
                    "tr",
                    "tier_1_clinical",
                    "verbatim_open",
                    "Public-Domain-Statute",
                    "TMK Madde 40",
                    "https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721",
                    "2026-12-16",
                    180_u16,
                    "Türk Medeni Kanunu Madde 40 ve Sağlık Raporu",
                    "Işık ve sağlık koşulları ile mahkeme izni başvuru süreci.",
                ),
                (
                    "law-tr-tmk40-kmr",
                    "TR",
                    "kmr",
                    "tier_2_specialist",
                    "cited_summary",
                    "CC-BY-SA-4.0",
                    "TMK Madde 40 Kurmanji Summary",
                    "https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721",
                    "2026-12-16",
                    180_u16,
                    "Tenduristî û Qanûna Medenî Xala 40",
                    "Rêbera tenduristî û mafên qanûnî li Tirkiyê.",
                ),
                (
                    "law-tr-tmk40-ar",
                    "TR",
                    "ar",
                    "tier_2_specialist",
                    "cited_summary",
                    "CC-BY-SA-4.0",
                    "TMK Art 40 Arabic Summary",
                    "https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721",
                    "2026-12-16",
                    180_u16,
                    "الإجراءات القانونية والصحة المادة 40",
                    "ملخص إجراءات الاعتراف القانوني بالنوع الاجتماعي والصحة.",
                ),
                (
                    "hr-global-expired-001",
                    "GLOBAL",
                    "en",
                    "tier_3_harm_reduction",
                    "cited_summary",
                    "CC-BY-SA-4.0",
                    "Old Monitoring Note",
                    "https://example.org/old",
                    "2024-01-01",
                    180_u16,
                    "Legacy Potassium Check",
                    "Outdated monitoring record for expiration testing.",
                ),
            ];

            for d in docs {
                let t_norm = normalize_for_fts(d.10);
                let b_norm = normalize_for_fts(d.11);
                conn.execute(
                    "INSERT INTO kb_documents (
                        doc_id, jurisdiction, language, evidence_tier, content_mode,
                        license, source_citation, source_url, last_verified, review_cycle_days,
                        title_verbatim, body_verbatim, title_norm, body_norm
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                    rusqlite::params![
                        d.0, d.1, d.2, d.3, d.4, d.5, d.6, d.7, d.8, d.9, d.10, d.11, t_norm,
                        b_norm
                    ],
                )
                .unwrap();
                conn.execute(
                    "INSERT INTO kb_fts (
                        doc_id, jurisdiction, language, title_verbatim, body_verbatim, title_norm, body_norm
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    rusqlite::params![d.0, d.1, d.2, d.10, d.11, t_norm, b_norm],
                )
                .unwrap();
            }

            let pack_version_i64 = i64::try_from(pack_version).unwrap();
            conn.execute(
                "INSERT INTO kb_meta (id, schema_version, pack_version, created_utc, doc_count)
                 VALUES (1, ?1, ?2, '2026-12-16', ?3)",
                rusqlite::params![KB_SCHEMA_VERSION, pack_version_i64, docs.len() as u32],
            )
            .unwrap();
            conn.execute_batch("INSERT INTO kb_fts(kb_fts) VALUES('optimize'); VACUUM;")
                .unwrap();
        }
        let bytes = fs::read(&db_path).unwrap();
        let _ = fs::remove_dir_all(&dir);
        (bytes, 4)
    }

    #[test]
    fn concurrent_compilations_are_isolated_and_byte_identical() {
        let created = IsoDateUtc::parse("2026-12-16").unwrap();
        let handles: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(move || {
                    let mut entries = BTreeMap::new();
                    entries.insert(
                        "law-tr-tmk40-tr".to_owned(),
                        PackSourceEntry {
                            frontmatter: KbFrontmatter {
                                doc_id: "law-tr-tmk40-tr".to_owned(),
                                jurisdiction: Jurisdiction::parse("TR").unwrap(),
                                language: Bcp47Language::Tr,
                                evidence_tier: EvidenceTier::Tier1Clinical,
                                content_mode: ContentMode::VerbatimOpen,
                                license: "Public-Domain-Statute".to_owned(),
                                source_citation: "TMK Madde 40".to_owned(),
                                source_url: "https://www.mevzuat.gov.tr/".to_owned(),
                                last_verified: created,
                                review_cycle_days: 180,
                            },
                            title_verbatim: "Türk Medeni Kanunu Madde 40".to_owned(),
                            body_verbatim: "Sağlık ve ışık koşulları.".to_owned(),
                        },
                    );
                    compile_pack_bytes_deterministic(&entries, 2, created).unwrap()
                })
            })
            .collect();

        let outputs: Vec<Vec<u8>> = handles
            .into_iter()
            .map(|h| h.join().expect("compile thread panicked"))
            .collect();
        assert!(outputs[0].len() > 4096);
        for out in &outputs[1..] {
            assert_eq!(out, &outputs[0]);
        }
    }

    #[test]
    fn tamper_and_rollback_suite_rejects_every_attack_vector() {
        let signing = SigningKey::from_bytes(&[42_u8; 32]);
        let wrong_signing = SigningKey::from_bytes(&[99_u8; 32]);
        let key_cfg = VerifierKeyConfig {
            verifying_key_bytes: signing.verifying_key().to_bytes(),
        };
        let wrong_key_cfg = VerifierKeyConfig {
            verifying_key_bytes: wrong_signing.verifying_key().to_bytes(),
        };

        let (pack_v2, count) = build_sample_pack_bytes(2);
        let created = IsoDateUtc::parse("2026-12-16").unwrap();
        let manifest_v2 = sign_pack_manifest(&signing, &pack_v2, 2, created, count);
        let dest = unique_temp_dir("tamper_dest");

        // 1. Valid fresh install succeeds
        let installed = install_verified_pack_atomic(
            &pack_v2,
            &manifest_v2,
            key_cfg,
            None,
            &dest,
            "active.pack",
        )
        .unwrap();
        assert!(installed.exists());

        // 2. Tamper: 1-bit flip in `.pack` payload -> DigestMismatch
        let mut flipped = pack_v2.clone();
        flipped[100] ^= 0x01;
        assert!(matches!(
            install_verified_pack_atomic(
                &flipped,
                &manifest_v2,
                key_cfg,
                None,
                &dest,
                "active.pack"
            ),
            Err(KbError::DigestMismatch)
        ));

        // 3. Tamper: corrupted signature byte -> SignatureVerificationFailed
        let mut bad_sig = manifest_v2.clone();
        let first_char = if bad_sig.ed25519_signature_hex.starts_with('0') {
            '1'
        } else {
            '0'
        };
        bad_sig.ed25519_signature_hex =
            format!("{first_char}{}", &bad_sig.ed25519_signature_hex[1..]);
        assert!(matches!(
            install_verified_pack_atomic(&pack_v2, &bad_sig, key_cfg, None, &dest, "active.pack"),
            Err(KbError::SignatureVerificationFailed)
        ));

        // 4. Tamper: unsigned / empty signature -> SignatureVerificationFailed
        let mut unsigned = manifest_v2.clone();
        unsigned.ed25519_signature_hex.clear();
        assert!(matches!(
            install_verified_pack_atomic(&pack_v2, &unsigned, key_cfg, None, &dest, "active.pack"),
            Err(KbError::SignatureVerificationFailed)
        ));

        // 5. Tamper: wrong verifying key -> SignatureVerificationFailed
        assert!(matches!(
            install_verified_pack_atomic(
                &pack_v2,
                &manifest_v2,
                wrong_key_cfg,
                None,
                &dest,
                "active.pack"
            ),
            Err(KbError::SignatureVerificationFailed)
        ));

        // 6. Rollback attack: older pack_version (1 < 2) or equal pack_version (2 <= 2) -> RollbackRejected
        let (pack_v1, count1) = build_sample_pack_bytes(1);
        let manifest_v1 = sign_pack_manifest(&signing, &pack_v1, 1, created, count1);
        assert!(matches!(
            install_verified_pack_atomic(
                &pack_v1,
                &manifest_v1,
                key_cfg,
                Some(2),
                &dest,
                "active.pack"
            ),
            Err(KbError::RollbackRejected {
                candidate: 1,
                active: 2
            })
        ));
        assert!(matches!(
            install_verified_pack_atomic(
                &pack_v2,
                &manifest_v2,
                key_cfg,
                Some(2),
                &dest,
                "active.pack"
            ),
            Err(KbError::RollbackRejected {
                candidate: 2,
                active: 2
            })
        ));

        // 7. Tamper: signed manifest lies about doc_count vs internal SQLite kb_meta -> ManifestSqliteMismatch
        let forged_meta_manifest = sign_pack_manifest(&signing, &pack_v2, 3, created, count);
        assert!(matches!(
            install_verified_pack_atomic(
                &pack_v2,
                &forged_meta_manifest,
                key_cfg,
                Some(2),
                &dest,
                "active.pack"
            ),
            Err(KbError::ManifestSqliteMismatch)
        ));

        let _ = fs::remove_dir_all(&dest);
    }

    #[test]
    fn multilingual_search_handles_tr_kmr_ar_ttl_and_clock_skew() {
        let signing = SigningKey::from_bytes(&[7_u8; 32]);
        let key_cfg = VerifierKeyConfig {
            verifying_key_bytes: signing.verifying_key().to_bytes(),
        };
        let (pack_bytes, count) = build_sample_pack_bytes(1);
        let today = IsoDateUtc::parse("2026-12-16").unwrap();
        let manifest = sign_pack_manifest(&signing, &pack_bytes, 1, today, count);
        let dest = unique_temp_dir("search_dest");

        let pack_path =
            install_verified_pack_atomic(&pack_bytes, &manifest, key_cfg, None, &dest, "kb.pack")
                .unwrap();
        let store = KbStore::open_readonly(&pack_path).unwrap();

        // Turkish uppercase İ/I/ı folding: SAĞLIK + IŞIK matches sağlık + ışık
        let tr_res = store
            .search(&SearchQuery::new("SAĞLIK IŞIK?", today))
            .unwrap();
        assert_eq!(tr_res.hits[0].doc_id, "law-tr-tmk40-tr");
        assert!(tr_res.hits[0].rag_eligible);
        assert!(tr_res.rag_confidence_passed);

        // Kurmanji mistyped on Turkish keyboard: tenduristı matches Tenduristî
        let kmr_res = store
            .search(&SearchQuery::new("tenduristı qanuna", today))
            .unwrap();
        assert_eq!(kmr_res.hits[0].doc_id, "law-tr-tmk40-kmr");
        assert!(kmr_res.hits[0].rag_eligible);

        // Arabic with harakat & alef-hamza variations: الصِّحَّة الاجراءات
        let ar_res = store
            .search(&SearchQuery::new("الصِّحَّةُ الاجراءات", today))
            .unwrap();
        assert_eq!(ar_res.hits[0].doc_id, "law-tr-tmk40-ar");
        assert!(ar_res.hits[0].rag_eligible);

        // Expired document: viewable offline, excluded from RAG fail-closed
        let exp_res = store
            .search(&SearchQuery::new("Legacy Potassium", today))
            .unwrap();
        assert_eq!(exp_res.hits[0].doc_id, "hr-global-expired-001");
        assert!(matches!(
            exp_res.hits[0].ttl_status,
            TtlStatus::Expired { .. }
        ));
        assert!(!exp_res.hits[0].rag_eligible);
        assert!(!exp_res.rag_confidence_passed);

        // Offline clock-skew (RTC reset to 1970-01-01): fails closed for RAG!
        let rtc_reset = IsoDateUtc::parse("1970-01-01").unwrap();
        let skew_res = store
            .search(&SearchQuery::new("SAĞLIK", rtc_reset))
            .unwrap();
        assert_eq!(skew_res.hits[0].doc_id, "law-tr-tmk40-tr");
        assert!(matches!(
            skew_res.hits[0].ttl_status,
            TtlStatus::ClockSkewSuspected { .. }
        ));
        assert!(!skew_res.hits[0].rag_eligible);
        assert!(!skew_res.rag_confidence_passed);

        let _ = fs::remove_dir_all(&dest);
    }
}
