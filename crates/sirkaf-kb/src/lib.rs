#![forbid(unsafe_code)]
//! Cryptographically verified knowledge-base schema, manifest verification
//! boundaries, and SQLite + FTS5 normalized shadow-column storage for Sirkaf.
//!
//! # Safety Contract
//! - `#![forbid(unsafe_code)]` (links bundled C SQLite3 via `rusqlite` `bundled`).
//! - Production Ed25519 verifying keys are never hardcoded without explicit
//!   human approval (`AGENTS.md` Stop Gate #2).

pub mod schema;

pub use schema::{
    compute_sha256_bytes, initialize_schema, Bcp47Language, ContentMode, EvidenceTier,
    Jurisdiction, KbError, KbFrontmatter, KbSchemaError, PackManifest, VerifierKeyConfig,
    KB_SCHEMA_VERSION, SCHEMA_V1_SQL,
};
