#![forbid(unsafe_code)]
//! Deterministic query routing, offline orchestration, and feature-gated
//! synchronous HTTPS RAG transport policy for Sirkaf.
//!
//! # Safety Contract
//! - `#![forbid(unsafe_code)]`
//! - Synchronous blocking I/O only (zero `tokio`, zero `hyper`).
//! - Outbound networking is compiled ONLY when the optional `rag-https` Cargo
//!   feature is enabled; default builds (`offline` flavor) contain zero HTTP/TLS
//!   dependencies.

use sirkaf_kb::KB_SCHEMA_VERSION;
use sirkaf_safety::{evaluate_pre_llm_red_flags, RedFlagDecision};

pub mod calculators;
pub mod offline;
pub mod rag;
pub mod router;

pub use offline::{
    import_verified_pack_files, OfflineError, OfflinePack, OfflinePackInfo, OfflineSearchHit,
    OfflineSearchOutcome, OfflineSearchQuery, MAX_MANIFEST_IMPORT_BYTES, MAX_PACK_IMPORT_BYTES,
};
pub use rag::{
    validate_https_endpoint, RagFallbackReason, RagRequestConfig, RagTransport, MAX_RAG_PASSAGES,
    MAX_REDIRECTS, MAX_RESPONSE_BYTES,
};
pub use router::{
    route_guarded_query, route_guarded_query_with_transport, GuardedQueryOutcome, RagSummaryOutcome,
};

/// Compile-time flag indicating whether the optional `rag-https` transport
/// feature was linked into this build.
pub const RAG_HTTPS_COMPILED: bool = cfg!(feature = "rag-https");

/// Returns the active knowledge-pack schema version supported by `sirkaf-core`.
#[must_use]
pub const fn core_schema_version() -> u32 {
    KB_SCHEMA_VERSION
}

/// Phase 1 deterministic pre-routing entry point delegating to `sirkaf-safety`.
#[must_use]
pub fn screen_query_red_flags(query: &str, locale_hint: Option<&str>) -> RedFlagDecision {
    evaluate_pre_llm_red_flags(query, locale_hint)
}

#[cfg(feature = "rag-https")]
pub mod transport_policy {
    //! Hard transport invariants enforced on opt-in `rag-https` requests.

    /// Maximum response payload accepted from an opt-in extractive RAG endpoint.
    pub const MAX_RESPONSE_BYTES: usize = 64 * 1024;

    /// Redirects are strictly disabled to prevent open-redirect or SSRF pivots.
    pub const MAX_REDIRECTS: u32 = 0;

    /// Validates that a user-configured endpoint strictly uses `https://` with
    /// a non-empty authority component.
    pub fn validate_https_endpoint(url: &str) -> Result<(), &'static str> {
        let rest = url
            .strip_prefix("https://")
            .ok_or("endpoint URL must begin with https://")?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if authority.is_empty() || authority.contains(char::is_whitespace) {
            return Err("endpoint URL must include a valid host");
        }
        Ok(())
    }

    /// Verifies that the `ring` TLS crypto provider, `webpki-roots` trust
    /// anchors, and synchronous `ureq::Agent` type are linked and initialized.
    ///
    /// Note: `rustls 0.23.49+` marks `ring::default_provider` deprecated for
    /// lacking post-quantum ML-KEM, but Sirkaf mandates `ring` over `aws-lc-rs`
    /// for deterministic 32-bit `armeabi-v7a` Android NDK cross-compilation
    /// (`AGENTS.md` §5).
    #[must_use]
    pub fn tls_stack_fingerprint() -> (&'static str, usize, usize) {
        #[allow(deprecated)]
        let provider = rustls::crypto::ring::default_provider();
        let root_count = webpki_roots::TLS_SERVER_ROOTS.len();
        let cipher_count = provider.cipher_suites.len();
        let agent_type = core::any::type_name::<ureq::Agent>();
        // Touch `ring` directly so dual-ABI NDK link verification exercises ring symbols.
        let digest = ring::digest::digest(&ring::digest::SHA256, agent_type.as_bytes());
        (agent_type, root_count, cipher_count + digest.as_ref().len())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn enforces_https_only_endpoints() {
            assert!(validate_https_endpoint("https://rag.example.org/v1/chat/completions").is_ok());
            assert!(validate_https_endpoint("http://rag.example.org/v1").is_err());
            assert!(validate_https_endpoint("https://").is_err());
            assert!(validate_https_endpoint("file:///etc/passwd").is_err());
        }

        #[test]
        fn ring_rustls_webpki_and_ureq_stack_links_cleanly() {
            let (agent_name, roots, metric) = tls_stack_fingerprint();
            assert!(agent_name.contains("Agent"));
            assert!(roots > 0);
            assert!(metric > 32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_schema_version_and_feature_flag() {
        assert_eq!(core_schema_version(), 1);
        assert_eq!(RAG_HTTPS_COMPILED, cfg!(feature = "rag-https"));
        assert_eq!(
            screen_query_red_flags("estradiol conversion", Some("en")),
            RedFlagDecision::Clear
        );
    }
}
