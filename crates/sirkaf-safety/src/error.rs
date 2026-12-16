//! Error types for deterministic safety checks and calculator contracts.

use core::fmt;

/// Deterministic failure modes returned by `sirkaf-safety` pure functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SafetyError {
    /// Input was `NaN`, `+inf`, or `-inf`.
    NonFiniteInput,
    /// Input was strictly negative where a non-negative quantity is required.
    NegativeInput,
    /// Parameter must be finite and strictly greater than zero.
    ZeroOrNegativeParameter {
        /// Name of the invalid input field.
        field: &'static str,
    },
    /// Date string did not match strict `YYYY-MM-DD` Gregorian calendar format.
    InvalidDateFormat,
    /// Clinical or pharmacokinetic subsystem awaiting Phase 2 primary-literature
    /// provenance dossier approval (`AGENTS.md` Stop Gate #1).
    ProvenanceNotLocked {
        /// Identifier of the gated subsystem.
        subsystem: &'static str,
    },
}

impl fmt::Display for SafetyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteInput => write!(f, "input must be a finite number"),
            Self::NegativeInput => write!(f, "input must be non-negative"),
            Self::ZeroOrNegativeParameter { field } => {
                write!(f, "parameter `{field}` must be finite and strictly positive")
            }
            Self::InvalidDateFormat => write!(f, "invalid ISO-8601 UTC date (expected YYYY-MM-DD)"),
            Self::ProvenanceNotLocked { subsystem } => write!(
                f,
                "subsystem `{subsystem}` is locked pending human primary-literature provenance approval"
            ),
        }
    }
}

impl std::error::Error for SafetyError {}
