//! Fail-closed post-LLM `(value, unit)`, range, standalone-number, and citation
//! verification contracts.

use serde::{Deserialize, Serialize};

/// Reference to a verbatim knowledge-base passage provided to an extractive LLM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePassageRef<'a> {
    pub doc_id: &'a str,
    pub verbatim_text: &'a str,
}

/// Concrete reason an extractive LLM summary was rejected fail-closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationFailure {
    EmptySources,
    MissingCitationTag,
    UnknownCitationDocId(String),
    UngroundedValueUnit { raw: String },
    UngroundedStandaloneNumber { raw: String },
    VerifierNotYetCalibrated,
}

/// Result of post-LLM extractive grounding verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationOutcome {
    Verified,
    RejectedFailClosed(VerificationFailure),
}

/// Validates that every numeric value, unit, range, and citation in `summary`
/// is grounded in `allowed_sources`.
///
/// Phase 1 strictly fails closed so an uncalibrated verifier can never pass an
/// LLM response.
#[must_use]
pub fn verify_extractive_summary(
    _summary: &str,
    allowed_sources: &[SourcePassageRef<'_>],
) -> VerificationOutcome {
    if allowed_sources.is_empty() {
        return VerificationOutcome::RejectedFailClosed(VerificationFailure::EmptySources);
    }
    VerificationOutcome::RejectedFailClosed(VerificationFailure::VerifierNotYetCalibrated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_verifier_always_fails_closed() {
        assert_eq!(
            verify_extractive_summary("test", &[]),
            VerificationOutcome::RejectedFailClosed(VerificationFailure::EmptySources)
        );
        let src = [SourcePassageRef {
            doc_id: "law-tr-tmk40-001",
            verbatim_text: "TMK Madde 40",
        }];
        assert_eq!(
            verify_extractive_summary("TMK Madde 40 [law-tr-tmk40-001]", &src),
            VerificationOutcome::RejectedFailClosed(VerificationFailure::VerifierNotYetCalibrated)
        );
    }
}
