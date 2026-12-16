#![forbid(unsafe_code)]
//! Cryptographically verified knowledge-base schema, pure-Rust multilingual
//! normalization (`en`/`tr`/`kmr`/`ckb`/`ar`), Ed25519 + SHA-256 anti-rollback
//! verification, atomic read-only SQLite swaps, and composite BM25 search.
//!
//! # Safety Contract
//! - `#![forbid(unsafe_code)]` (links bundled C SQLite3 via `rusqlite` `bundled`).
//! - Production Ed25519 verifying keys are never hardcoded without explicit
//!   human approval (`AGENTS.md` Stop Gate #2).

pub mod crypto;
pub mod normalize;
pub mod schema;
pub mod store;

pub use crypto::{
    canonical_manifest_payload, decode_hex, encode_hex_lower, sign_pack_manifest,
    sign_pack_manifest_from_seed_hex, verifier_key_from_hex, verify_pack_and_manifest,
};
pub use normalize::{build_safe_fts5_or_query, normalize_for_fts, SafeFtsQuery};
pub use schema::{
    compute_sha256_bytes, initialize_schema, Bcp47Language, ContentMode, EvidenceTier,
    Jurisdiction, KbError, KbFrontmatter, KbSchemaError, PackManifest, VerifierKeyConfig,
    KB_SCHEMA_VERSION, SCHEMA_V1_SQL,
};
pub use store::{
    compile_pack_bytes_deterministic, install_verified_pack_atomic, KbStore, PackMeta,
    PackSourceEntry, SearchHit, SearchOutcome, SearchQuery, DEFAULT_MIN_BM25_PER_TOKEN,
    DEFAULT_MIN_TERM_COVERAGE,
};
