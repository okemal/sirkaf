#![forbid(unsafe_code)]
//! Deterministic safety, calendar TTL, numerical validation, and verification
//! contracts for Sirkaf.
//!
//! # Safety Contract
//! - `#![forbid(unsafe_code)]`
//! - Zero filesystem I/O, zero network access, zero system-clock syscalls.
//! - Clinical SI conversion constants, pharmacokinetic rate parameters, ester
//!   molecular weights, sanity-alert bounds, and reference ranges are gated on
//!   explicit human sign-off of the Phase 2 Mathematical & Primary-Literature
//!   Provenance Dossier (`AGENTS.md` Stop Gate #1).

pub mod date;
pub mod error;
pub mod labs;
pub mod pk;
pub mod red_flags;
pub mod verifier;
pub mod volume;

pub use date::{evaluate_ttl, IsoDateUtc, TtlStatus};
pub use error::SafetyError;
pub use labs::{
    convert_lab_value, validate_non_negative_finite, validate_positive_finite, LabAnalyte,
    LabConversionResult, LabUnit, SanityNotice,
};
pub use pk::{
    evaluate_three_compartment_curve, PkCompartmentParams, PkCurveOutput, PkPoint, PkScheduleQuery,
};
pub use red_flags::{evaluate_pre_llm_red_flags, RedFlagCategory, RedFlagDecision};
pub use verifier::{
    verify_extractive_summary, SourcePassageRef, VerificationFailure, VerificationOutcome,
};
pub use volume::{compute_injection_volume, TypoGuardAlert, VolumeCalcInput, VolumeCalcOutput};
