//! Thin facade re-exporting the human-approved deterministic calculators from
//! `sirkaf-safety` for `sirkaf-core` orchestration and `sirkaf-ffi` bindings.

pub use sirkaf_safety::{
    compute_injection_volume, convert_lab_value, evaluate_estradiol_preset_curve,
    evaluate_pre_llm_red_flags, evaluate_testosterone_preset_curve,
    evaluate_three_compartment_curve, supported_units_for_analyte, EstradiolPkPreset, HormoneEster,
    LabAnalyte, LabConversionResult, LabUnit, PkCompartmentParams, PkCurveOutput,
    PkEvidenceQuality, PkPoint, PkScheduleQuery, RedFlagCategory, RedFlagDecision, SafetyError,
    SanityNotice, SyringeDeadSpacePreset, TestosteronePkPreset, TtlStatus, TypoGuardAlert,
    VolumeCalcInput, VolumeCalcOutput,
};
