//! Thin Mozilla UniFFI shim for Kotlin (Alpha) and Swift (Beta).
//!
//! # Safety Contract
//! - Zero hand-written FFI pointer manipulation or business logic here.
//! - `#![forbid(unsafe_code)]` is intentionally omitted strictly because
//!   `uniffi::setup_scaffolding!()` expands macro-generated glue inside this
//!   crate (`AGENTS.md` §5). All pure-logic crates enforce forbid-level safety.

uniffi::setup_scaffolding!("sirkaf");

/// Returns the active Sirkaf knowledge-pack SQLite schema version.
#[uniffi::export]
#[must_use]
pub fn sirkaf_kb_schema_version() -> u32 {
    sirkaf_core::core_schema_version()
}

/// Reports whether the optional `rag-https` transport feature is compiled into
/// this native library (`false` for the air-gapped `offline` APK flavor).
#[uniffi::export]
#[must_use]
pub fn sirkaf_is_rag_https_compiled() -> bool {
    sirkaf_core::RAG_HTTPS_COMPILED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_metadata_probes_match_core() {
        assert_eq!(sirkaf_kb_schema_version(), 1);
        assert_eq!(sirkaf_is_rag_https_compiled(), cfg!(feature = "rag-https"));
    }
}
