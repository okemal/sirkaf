//! Clinical SI laboratory unit conversion contracts and numeric domain guards.
//!
//! Conversion constants and clinical sanity bounds remain locked until explicit
//! human approval of the Phase 2 Mathematical & Primary-Literature Provenance
//! Dossier (`AGENTS.md` Stop Gate #1).

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;

/// Supported clinical laboratory analytes for deterministic SI unit conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabAnalyte {
    Estradiol,
    Testosterone,
    Prolactin,
    Shbg,
    Lh,
    Fsh,
    Dht,
    Hematocrit,
    Hemoglobin,
    Potassium,
    Creatinine,
    Alt,
    Ast,
}

/// Supported clinical measurement units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabUnit {
    PgPerMl,
    PmolPerL,
    NgPerDl,
    NmolPerL,
    NgPerMl,
    MiuPerMl,
    IuPerL,
    UiuPerMl,
    MmolPerL,
    MgPerDl,
    UmolPerL,
    Percent,
    Proportion,
    GPerDl,
    GPerL,
    UPerL,
}

/// Non-diagnostic UI notice prompting the user to double-check units or decimals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanityNotice {
    None,
    ExtremeValueCheckUnit,
}

/// Output of a deterministic clinical SI unit conversion.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LabConversionResult {
    pub value: f64,
    pub from_unit: LabUnit,
    pub to_unit: LabUnit,
    pub sanity_notice: SanityNotice,
}

/// Rejects `NaN`, `±Inf`, and negative values; normalizes `-0.0` to `0.0`.
pub fn validate_non_negative_finite(value: f64) -> Result<f64, SafetyError> {
    if !value.is_finite() {
        return Err(SafetyError::NonFiniteInput);
    }
    if value < 0.0 {
        return Err(SafetyError::NegativeInput);
    }
    if value == 0.0 {
        Ok(0.0)
    } else {
        Ok(value)
    }
}

/// Rejects `NaN`, `±Inf`, zero, and negative values for strictly positive parameters.
pub fn validate_positive_finite(value: f64, field: &'static str) -> Result<f64, SafetyError> {
    if !value.is_finite() {
        return Err(SafetyError::NonFiniteInput);
    }
    if value <= 0.0 {
        return Err(SafetyError::ZeroOrNegativeParameter { field });
    }
    Ok(value)
}

/// Converts a clinical laboratory value between units.
///
/// Phase 1 enforces numeric domain validation and fails closed with
/// [`SafetyError::ProvenanceNotLocked`] until Phase 2 provenance dossier approval.
pub fn convert_lab_value(
    _analyte: LabAnalyte,
    value: f64,
    _from: LabUnit,
    _to: LabUnit,
) -> Result<LabConversionResult, SafetyError> {
    let _ = validate_non_negative_finite(value)?;
    Err(SafetyError::ProvenanceNotLocked {
        subsystem: "clinical_si_converter",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn rejects_non_finite_and_negative_inputs() {
        assert_eq!(
            validate_non_negative_finite(f64::NAN),
            Err(SafetyError::NonFiniteInput)
        );
        assert_eq!(
            validate_non_negative_finite(f64::INFINITY),
            Err(SafetyError::NonFiniteInput)
        );
        assert_eq!(
            validate_non_negative_finite(f64::NEG_INFINITY),
            Err(SafetyError::NonFiniteInput)
        );
        assert_eq!(
            validate_non_negative_finite(-0.0001),
            Err(SafetyError::NegativeInput)
        );
        let zero = validate_non_negative_finite(-0.0).unwrap();
        assert!(zero.is_sign_positive());
    }

    #[test]
    fn converter_validates_domain_and_gates_on_provenance() {
        assert_eq!(
            convert_lab_value(
                LabAnalyte::Estradiol,
                -10.0,
                LabUnit::PgPerMl,
                LabUnit::PmolPerL
            ),
            Err(SafetyError::NegativeInput)
        );
        assert_eq!(
            convert_lab_value(
                LabAnalyte::Estradiol,
                100.0,
                LabUnit::PgPerMl,
                LabUnit::PmolPerL
            ),
            Err(SafetyError::ProvenanceNotLocked {
                subsystem: "clinical_si_converter"
            })
        );
    }

    proptest! {
        #[test]
        fn negative_finite_numbers_always_rejected(v in -1e12_f64..-1e-12_f64) {
            prop_assert_eq!(validate_non_negative_finite(v), Err(SafetyError::NegativeInput));
        }

        #[test]
        fn non_negative_finite_numbers_accepted(v in 0.0_f64..1e12_f64) {
            let checked = validate_non_negative_finite(v).unwrap();
            prop_assert!(checked.is_finite() && checked >= 0.0);
        }
    }
}
