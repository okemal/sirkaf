//! Analytical 3-compartment pharmacokinetic depot curve contracts.
//!
//! No ester rate constants (`k1`, `k2`, `k3`, `F/Vd`) or solver implementations
//! are locked in Phase 1; production math waits for explicit human approval of
//! the Phase 2 Mathematical & Primary-Literature Provenance Dossier
//! (`AGENTS.md` Stop Gate #1).

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;
use crate::labs::{validate_non_negative_finite, validate_positive_finite};

/// Caller-supplied structural parameters for a linear 3-compartment PK model.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PkCompartmentParams {
    pub k1_per_day: f64,
    pub k2_per_day: f64,
    pub k3_per_day: f64,
    pub bioavailability_over_vd: f64,
    pub active_fraction: f64,
}

/// Input query for evaluating an educational population PK concentration curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PkScheduleQuery {
    pub dose_mg: f64,
    pub interval_days: f64,
    pub sample_times_days: Vec<f64>,
    pub steady_state: bool,
}

/// Single evaluated curve point including population variability envelope.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PkPoint {
    pub time_days: f64,
    pub median_concentration: f64,
    pub low_band_concentration: f64,
    pub high_band_concentration: f64,
}

/// Curve output and cycle-averaged steady-state mean concentration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PkCurveOutput {
    pub points: Vec<PkPoint>,
    pub cycle_mean_concentration: f64,
}

/// Evaluates an educational 3-compartment PK curve from caller-supplied parameters.
///
/// Phase 1 enforces strictly-positive rate/interval guards and fails closed with
/// [`SafetyError::ProvenanceNotLocked`] until Phase 2 confluent solver approval.
pub fn evaluate_three_compartment_curve(
    params: &PkCompartmentParams,
    query: &PkScheduleQuery,
) -> Result<PkCurveOutput, SafetyError> {
    let _ = validate_positive_finite(params.k1_per_day, "k1_per_day")?;
    let _ = validate_positive_finite(params.k2_per_day, "k2_per_day")?;
    let _ = validate_positive_finite(params.k3_per_day, "k3_per_day")?;
    let _ = validate_positive_finite(params.bioavailability_over_vd, "bioavailability_over_vd")?;
    let _ = validate_positive_finite(params.active_fraction, "active_fraction")?;
    let _ = validate_non_negative_finite(query.dose_mg)?;
    let _ = validate_positive_finite(query.interval_days, "interval_days")?;
    for &t in &query.sample_times_days {
        let _ = validate_non_negative_finite(t)?;
    }

    Err(SafetyError::ProvenanceNotLocked {
        subsystem: "pk_three_compartment",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_structural_pk_domains_before_provenance_gate() {
        let invalid_rate = PkCompartmentParams {
            k1_per_day: 0.0,
            k2_per_day: 1.0,
            k3_per_day: 2.0,
            bioavailability_over_vd: 1.0,
            active_fraction: 1.0,
        };
        let query = PkScheduleQuery {
            dose_mg: 4.0,
            interval_days: 7.0,
            sample_times_days: vec![0.0, 3.5, 7.0],
            steady_state: true,
        };
        assert_eq!(
            evaluate_three_compartment_curve(&invalid_rate, &query),
            Err(SafetyError::ZeroOrNegativeParameter {
                field: "k1_per_day"
            })
        );

        let valid_structural = PkCompartmentParams {
            k1_per_day: 0.5,
            ..invalid_rate
        };
        assert_eq!(
            evaluate_three_compartment_curve(&valid_structural, &query),
            Err(SafetyError::ProvenanceNotLocked {
                subsystem: "pk_three_compartment"
            })
        );
    }
}
