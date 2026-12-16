//! Opt-in strictly extractive RAG transport contracts and synchronous HTTPS
//! client (compiled only when `feature = "rag-https"` is enabled).
//!
//! # Security Invariants
//! - `https://`-only endpoints (cleartext HTTP, file, and empty hosts rejected).
//! - `max_redirects(0)` (zero redirects allowed).
//! - Strict connect and global timeouts.
//! - Hard `<= 64 KB` response body ceiling before JSON parsing.
//! - Uses `rustls` + `ring` + `webpki-roots` (zero `tokio`, `hyper`, OpenSSL,
//!   or `aws-lc-rs`).

use core::fmt;

use sirkaf_safety::VerificationFailure;

use crate::offline::OfflineSearchHit;

/// Maximum response payload accepted from an opt-in extractive RAG endpoint.
pub const MAX_RESPONSE_BYTES: usize = 64 * 1024;

/// Redirects are strictly disabled to prevent open-redirect or SSRF pivots.
pub const MAX_REDIRECTS: u32 = 0;

/// Maximum number of non-expired KB passages sent in one extractive prompt.
pub const MAX_RAG_PASSAGES: usize = 3;

/// User-supplied opt-in configuration for a single guarded RAG request.
/// Held strictly in memory and never persisted to disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RagRequestConfig {
    pub endpoint_url: String,
    pub model: String,
    pub bearer_token: Option<String>,
    pub user_consented: bool,
}

/// Concrete fail-closed reason why the guarded router fell back to verbatim KB
/// passages without returning an AI summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RagFallbackReason {
    NotCompiled,
    ConsentRequired,
    InvalidEndpoint { detail: String },
    NoFreshPassages,
    LowRetrievalConfidence,
    TransportError { detail: String },
    ResponseTooLarge,
    MalformedResponse,
    VerificationFailed(VerificationFailure),
}

impl fmt::Display for RagFallbackReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCompiled => write!(
                f,
                "opt-in HTTPS RAG is not compiled into this offline build"
            ),
            Self::ConsentRequired => write!(f, "explicit network-boundary consent is required"),
            Self::InvalidEndpoint { detail } => write!(f, "invalid HTTPS endpoint: {detail}"),
            Self::NoFreshPassages => {
                write!(f, "no fresh, non-expired passages available for AI summary")
            }
            Self::LowRetrievalConfidence => {
                write!(
                    f,
                    "local retrieval confidence below threshold; abstained without network call"
                )
            }
            Self::TransportError { detail } => write!(f, "HTTPS request failed: {detail}"),
            Self::ResponseTooLarge => write!(f, "remote response exceeded 64 KB safety cap"),
            Self::MalformedResponse => write!(f, "remote response was empty or malformed JSON"),
            Self::VerificationFailed(failure) => {
                write!(
                    f,
                    "AI summary rejected fail-closed by verifier ({failure:?})"
                )
            }
        }
    }
}

/// Synchronous transport abstraction enabling deterministic offline mock-LLM
/// testing without live internet access.
pub trait RagTransport {
    fn complete_extractive(
        &self,
        config: &RagRequestConfig,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<String, RagFallbackReason>;
}

/// Validates that a user-configured endpoint strictly uses `https://` with a
/// non-empty host and no whitespace or control characters.
pub fn validate_https_endpoint(url: &str) -> Result<(), &'static str> {
    let trimmed = url.trim();
    if trimmed != url {
        return Err("endpoint URL must not contain leading or trailing whitespace");
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("endpoint URL must not contain whitespace or control characters");
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or("endpoint URL must begin with https://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.starts_with(':') || authority.contains('@') {
        return Err("endpoint URL must include a valid host without embedded credentials");
    }
    Ok(())
}

/// Builds a strictly extractive system + user prompt containing ONLY verified,
/// non-expired KB passages tagged by `[doc_id]`.
#[must_use]
pub fn build_extractive_prompts(query: &str, passages: &[&OfflineSearchHit]) -> (String, String) {
    let system_prompt = "\
You are a strictly extractive summarizer for verified reference passages. \
Use ONLY facts present in the provided [doc_id] passages. \
NEVER invent numbers, units, dosages, treatment plans, or medical advice. \
Cite every claim using exact [doc_id] tags from the provided passages. \
If the passages do not answer the question, reply with a concise statement citing the closest [doc_id] passage without adding external facts."
        .to_owned();

    let mut user_prompt = String::new();
    user_prompt.push_str("User query:\n");
    user_prompt.push_str(query.trim());
    user_prompt.push_str("\n\nVerified reference passages:\n");
    for hit in passages.iter().take(MAX_RAG_PASSAGES) {
        user_prompt.push_str("\n[");
        user_prompt.push_str(&hit.doc_id);
        user_prompt.push_str("] ");
        user_prompt.push_str(&hit.title);
        user_prompt.push('\n');
        user_prompt.push_str(&hit.body);
        user_prompt.push('\n');
    }

    (system_prompt, user_prompt)
}

/// Extracts all valid `[doc_id]` citation tags present in a verified summary
/// that match the provided allowed source passages (preserving first-seen order).
#[must_use]
pub fn extract_cited_doc_ids(summary: &str, allowed: &[&OfflineSearchHit]) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = summary.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            if let Some(rel_end) = summary[i + 1..].find(']') {
                let candidate = summary[i + 1..i + 1 + rel_end].trim();
                if allowed.iter().any(|h| h.doc_id == candidate)
                    && !out.iter().any(|existing: &String| existing == candidate)
                {
                    out.push(candidate.to_owned());
                }
                i += rel_end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Parses an OpenAI-compatible `/v1/chat/completions` JSON payload capped at
/// `MAX_RESPONSE_BYTES` and returns the trimmed assistant message content.
#[cfg(feature = "rag-https")]
pub fn parse_openai_completion_bytes(raw: &[u8]) -> Result<String, RagFallbackReason> {
    if raw.len() > MAX_RESPONSE_BYTES {
        return Err(RagFallbackReason::ResponseTooLarge);
    }

    #[derive(serde::Deserialize)]
    struct ChatResponse {
        choices: Vec<ChatChoice>,
    }

    #[derive(serde::Deserialize)]
    struct ChatChoice {
        message: ChatMessage,
    }

    #[derive(serde::Deserialize)]
    struct ChatMessage {
        content: Option<String>,
    }

    let parsed: ChatResponse =
        serde_json::from_slice(raw).map_err(|_| RagFallbackReason::MalformedResponse)?;
    let content = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or(RagFallbackReason::MalformedResponse)?;

    Ok(content)
}

/// Default production transport when `rag-https` is compiled in (`standard` flavor).
#[cfg(feature = "rag-https")]
#[derive(Debug, Default, Clone, Copy)]
pub struct HttpsRagTransport;

#[cfg(feature = "rag-https")]
impl HttpsRagTransport {
    fn build_agent() -> ureq::Agent {
        use std::sync::Arc;
        use std::time::Duration;

        #[allow(deprecated)]
        let crypto = Arc::new(rustls::crypto::ring::default_provider());
        let tls = ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::Rustls)
            .root_certs(ureq::tls::RootCerts::WebPki)
            .unversioned_rustls_crypto_provider(crypto)
            .build();
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(MAX_REDIRECTS)
            .max_redirects_will_error(true)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(20)))
            .tls_config(tls)
            .build();
        ureq::Agent::new_with_config(config)
    }
}

#[cfg(feature = "rag-https")]
impl RagTransport for HttpsRagTransport {
    fn complete_extractive(
        &self,
        config: &RagRequestConfig,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<String, RagFallbackReason> {
        use std::io::Read;

        validate_https_endpoint(&config.endpoint_url).map_err(|detail| {
            RagFallbackReason::InvalidEndpoint {
                detail: detail.to_owned(),
            }
        })?;

        let model = config.model.trim();
        if model.is_empty() {
            return Err(RagFallbackReason::InvalidEndpoint {
                detail: "model name must not be empty".to_owned(),
            });
        }

        let payload = serde_json::json!({
            "model": model,
            "temperature": 0.0,
            "max_tokens": 320,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ]
        });

        let agent = Self::build_agent();
        let mut req = agent
            .post(&config.endpoint_url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json");
        if let Some(token) = config
            .bearer_token
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }

        let mut resp =
            req.send_json(&payload)
                .map_err(|err| RagFallbackReason::TransportError {
                    detail: format!("{err}"),
                })?;

        let mut buf = Vec::new();
        resp.body_mut()
            .as_reader()
            .take((MAX_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut buf)
            .map_err(|err| RagFallbackReason::TransportError {
                detail: format!("failed reading response body: {err}"),
            })?;

        parse_openai_completion_bytes(&buf)
    }
}

/// Offline stub transport used when `rag-https` is NOT compiled in (`offline` flavor).
#[cfg(not(feature = "rag-https"))]
#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineDisabledTransport;

#[cfg(not(feature = "rag-https"))]
impl RagTransport for OfflineDisabledTransport {
    fn complete_extractive(
        &self,
        _config: &RagRequestConfig,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<String, RagFallbackReason> {
        Err(RagFallbackReason::NotCompiled)
    }
}

/// Returns the default compile-time transport for this build.
#[cfg(feature = "rag-https")]
#[must_use]
pub fn default_rag_transport() -> HttpsRagTransport {
    HttpsRagTransport
}

/// Returns the disabled stub transport for offline builds (`!rag-https`).
#[cfg(not(feature = "rag-https"))]
#[must_use]
pub fn default_rag_transport() -> OfflineDisabledTransport {
    OfflineDisabledTransport
}
