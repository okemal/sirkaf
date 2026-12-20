#![forbid(unsafe_code)]
//! Deterministic clinical SI math, ester volumetric/MW calculations, analytical
//! 3-compartment pharmacokinetic curves, calendar TTL, pre-LLM red-flag rules,
//! and fail-closed post-LLM verification for Sirkaf.
//!
//! # Safety Contract
//! - `#![forbid(unsafe_code)]`
//! - Zero filesystem I/O, zero network access, zero system-clock syscalls.
//! - All constants and mathematical formulas conform to the human-approved
//!   Phase 2 Provenance Dossier (`docs/provenance-dossier-phase2.md`).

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
    convert_lab_value, supported_units_for_analyte, validate_non_negative_finite,
    validate_positive_finite, LabAnalyte, LabConversionResult, LabUnit, SanityNotice,
};
pub use pk::{
    evaluate_estradiol_preset_curve, evaluate_testosterone_preset_curve,
    evaluate_three_compartment_curve, EstradiolPkPreset, PkCompartmentParams, PkCurveOutput,
    PkEvidenceQuality, PkPoint, PkScheduleQuery, TestosteronePkPreset,
};
pub use red_flags::{evaluate_pre_llm_red_flags, RedFlagCategory, RedFlagDecision};
pub use verifier::{
    verify_extractive_summary, SourcePassageRef, VerificationFailure, VerificationOutcome,
};
pub use volume::{
    compute_injection_volume, HormoneEster, SyringeDeadSpacePreset, TypoGuardAlert,
    VolumeCalcInput, VolumeCalcOutput,
};
