//! Vial concentration, syringe draw volume, dead-space, and ester molecular
//! weight calculation contracts.
//!
//! Sanity bounds and ester molecular weights remain locked pending Phase 2 human
//! provenance approval (`AGENTS.md` Stop Gate #1).

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;
use crate::labs::{validate_non_negative_finite, validate_positive_finite};

/// User-entered parameters for deterministic injection-volume arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VolumeCalcInput {
    pub desired_dose_mg: f64,
    pub concentration_mg_per_ml: f64,
    pub dead_space_ml: f64,
    pub active_molecular_weight_ratio: Option<f64>,
}

/// Non-prescriptive typo/decimal-error warning for syringe draw calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypoGuardAlert {
    None,
    PossibleTenfoldDecimalError,
    HighInjectionVolumeReview,
}

/// Output of a deterministic syringe draw-volume calculation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VolumeCalcOutput {
    pub draw_volume_ml: f64,
    pub total_vial_consumption_ml: f64,
    pub active_hormone_equivalent_mg: Option<f64>,
    pub alert: TypoGuardAlert,
}

/// Computes syringe draw volume and dead-space consumption from user inputs.
///
/// Phase 1 validates numeric domains and fails closed with
/// [`SafetyError::ProvenanceNotLocked`] until Phase 2 provenance approval.
pub fn compute_injection_volume(input: &VolumeCalcInput) -> Result<VolumeCalcOutput, SafetyError> {
    let _ = validate_non_negative_finite(input.desired_dose_mg)?;
    let _ = validate_positive_finite(input.concentration_mg_per_ml, "concentration_mg_per_ml")?;
    let _ = validate_non_negative_finite(input.dead_space_ml)?;
    if let Some(ratio) = input.active_molecular_weight_ratio {
        let _ = validate_positive_finite(ratio, "active_molecular_weight_ratio")?;
    }

    Err(SafetyError::ProvenanceNotLocked {
        subsystem: "injection_volume_calculator",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_concentration_and_gates_on_provenance() {
        let bad = VolumeCalcInput {
            desired_dose_mg: 4.0,
            concentration_mg_per_ml: 0.0,
            dead_space_ml: 0.05,
            active_molecular_weight_ratio: None,
        };
        assert_eq!(
            compute_injection_volume(&bad),
            Err(SafetyError::ZeroOrNegativeParameter {
                field: "concentration_mg_per_ml"
            })
        );

        let ok_shape = VolumeCalcInput {
            concentration_mg_per_ml: 40.0,
            ..bad
        };
        assert_eq!(
            compute_injection_volume(&ok_shape),
            Err(SafetyError::ProvenanceNotLocked {
                subsystem: "injection_volume_calculator"
            })
        );
    }
}
