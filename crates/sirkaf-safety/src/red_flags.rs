//! Deterministic pre-LLM acute emergency red-flag screening contracts.

use serde::{Deserialize, Serialize};

/// Categories of acute medical or crisis red flags intercepted locally before
/// any search or optional LLM call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedFlagCategory {
    SelfHarmOrSuicideCrisis,
    AcuteThromboembolicOrCardiopulmonary,
    AcuteNeurologicOrVisionLoss,
    SevereAllergicOrAnaphylactic,
}

/// Deterministic decision returned by pre-LLM red-flag screening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedFlagDecision {
    /// No acute emergency pattern matched.
    Clear,
    /// Acute emergency pattern matched; short-circuit immediately to crisis UI.
    Intercepted {
        category: RedFlagCategory,
        matched_rule_id: &'static str,
    },
}

/// Evaluates a user query against local pre-LLM red-flag rules.
///
/// Phase 1 establishes the pure-function contract; curated multilingual rule
/// tables (`en`/`tr`/`kmr`/`ar`) are implemented in Phase 2/4.
#[must_use]
pub fn evaluate_pre_llm_red_flags(_query: &str, _locale_hint: Option<&str>) -> RedFlagDecision {
    RedFlagDecision::Clear
}
