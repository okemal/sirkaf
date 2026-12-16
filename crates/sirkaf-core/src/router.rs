//! Deterministic `<150`-LOC query router: red-flag short-circuit -> FTS5 search
//! -> freshness filter -> BM25 abstention -> consent boundary -> fail-closed verifier.

use sirkaf_safety::{
    verify_extractive_summary, RedFlagCategory, RedFlagDecision, SourcePassageRef,
    VerificationOutcome,
};

use crate::offline::{OfflineError, OfflinePack, OfflineSearchHit, OfflineSearchQuery};
use crate::rag::{
    build_extractive_prompts, default_rag_transport, extract_cited_doc_ids,
    validate_https_endpoint, RagFallbackReason, RagRequestConfig, RagTransport, MAX_RAG_PASSAGES,
};
use crate::screen_query_red_flags;

/// Outcome of the optional guarded RAG stage, always paired with verbatim hits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RagSummaryOutcome {
    NotRequested,
    VerifiedSummary {
        text: String,
        cited_doc_ids: Vec<String>,
    },
    FallbackToVerbatim {
        reason: RagFallbackReason,
    },
}

/// Complete deterministic router response.
#[derive(Debug, Clone, PartialEq)]
pub enum GuardedQueryOutcome {
    EmergencyIntercepted {
        category: RedFlagCategory,
        matched_rule_id: &'static str,
    },
    Answered {
        hits: Vec<OfflineSearchHit>,
        rag_confidence_passed: bool,
        rag_summary: RagSummaryOutcome,
    },
}

/// Runs the guarded query pipeline using the build's default transport.
pub fn route_guarded_query(
    pack: &OfflinePack,
    query: &OfflineSearchQuery,
    locale_hint: Option<&str>,
    rag_config: Option<&RagRequestConfig>,
) -> Result<GuardedQueryOutcome, OfflineError> {
    let transport = default_rag_transport();
    route_guarded_query_with_transport(pack, query, locale_hint, rag_config, &transport)
}

/// Runs the deterministic router against an injected `RagTransport`.
pub fn route_guarded_query_with_transport<T: RagTransport>(
    pack: &OfflinePack,
    query: &OfflineSearchQuery,
    locale_hint: Option<&str>,
    rag_config: Option<&RagRequestConfig>,
    transport: &T,
) -> Result<GuardedQueryOutcome, OfflineError> {
    if let RedFlagDecision::Intercepted {
        category,
        matched_rule_id,
    } = screen_query_red_flags(&query.text, locale_hint)
    {
        return Ok(GuardedQueryOutcome::EmergencyIntercepted {
            category,
            matched_rule_id,
        });
    }
    let search = pack.search(query)?;
    let rag_summary = match rag_config {
        None => RagSummaryOutcome::NotRequested,
        Some(cfg) => evaluate_guarded_rag(
            &query.text,
            &search.hits,
            search.rag_confidence_passed,
            cfg,
            transport,
        ),
    };
    Ok(GuardedQueryOutcome::Answered {
        hits: search.hits,
        rag_confidence_passed: search.rag_confidence_passed,
        rag_summary,
    })
}

fn evaluate_guarded_rag<T: RagTransport>(
    query_text: &str,
    hits: &[OfflineSearchHit],
    rag_confidence_passed: bool,
    cfg: &RagRequestConfig,
    transport: &T,
) -> RagSummaryOutcome {
    if !cfg.user_consented {
        return RagSummaryOutcome::FallbackToVerbatim {
            reason: RagFallbackReason::ConsentRequired,
        };
    }
    if let Err(detail) = validate_https_endpoint(&cfg.endpoint_url) {
        return RagSummaryOutcome::FallbackToVerbatim {
            reason: RagFallbackReason::InvalidEndpoint {
                detail: detail.to_owned(),
            },
        };
    }
    let fresh: Vec<&OfflineSearchHit> = hits
        .iter()
        .filter(|h| h.rag_eligible && h.ttl_status.is_eligible_for_rag())
        .take(MAX_RAG_PASSAGES)
        .collect();
    if fresh.is_empty() {
        return RagSummaryOutcome::FallbackToVerbatim {
            reason: RagFallbackReason::NoFreshPassages,
        };
    }
    if !rag_confidence_passed {
        return RagSummaryOutcome::FallbackToVerbatim {
            reason: RagFallbackReason::LowRetrievalConfidence,
        };
    }

    let (sys, usr) = build_extractive_prompts(query_text, &fresh);
    let raw = match transport.complete_extractive(cfg, &sys, &usr) {
        Ok(text) => text,
        Err(reason) => return RagSummaryOutcome::FallbackToVerbatim { reason },
    };
    let refs: Vec<SourcePassageRef<'_>> = fresh
        .iter()
        .map(|h| SourcePassageRef {
            doc_id: &h.doc_id,
            verbatim_text: &h.body,
        })
        .collect();
    match verify_extractive_summary(&raw, &refs) {
        VerificationOutcome::Verified => RagSummaryOutcome::VerifiedSummary {
            cited_doc_ids: extract_cited_doc_ids(&raw, &fresh),
            text: raw,
        },
        VerificationOutcome::RejectedFailClosed(err) => RagSummaryOutcome::FallbackToVerbatim {
            reason: RagFallbackReason::VerificationFailed(err),
        },
    }
}
