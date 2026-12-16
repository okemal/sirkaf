//! Cancellation-free analytical 3-compartment pharmacokinetic depot curve
//! evaluator and approved injectable estradiol ester presets.
//!
//! # Mathematical Formulation (`docs/provenance-dossier-phase2.md` §3)
//! Solves $\dot{\mathbf{x}} = \mathbf{A}\mathbf{x}$ with lower-bidiagonal
//! matrix $\mathbf{A}$ (diagonal $(-k_1, -k_2, -k_3)$, subdiagonal $(k_1, k_2)$)
//! via scaling-and-squaring of the exact $3\times 3$ lower-triangular matrix
//! exponential $\mathbf{E}(t) = \exp(\mathbf{A}t)$, paired with exact 3-line
//! forward substitution on $(\mathbf{I} - \mathbf{E}(\tau))\mathbf{x}_{\text{ss}}(0^+) = (D, 0, 0)^T$
//! using cancellation-free diagonals $-\operatorname{expm1}(-k_i \tau) > 0$.
//!
//! Because $(k_i - k_j)$ never appears in any denominator, the evaluator is
//! smooth, strictly non-negative, and exact even at confluent ($k_1 = k_2 = k_3$)
//! or near-confluent ($|k_i - k_j| = 10^{-12}$) rate constants.

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;
use crate::labs::{validate_non_negative_finite, validate_positive_finite};

/// Default real-world inter-individual biological spread envelope (`0.60x–1.65x`).
const DEFAULT_BAND_LOW: f64 = 0.60;
const DEFAULT_BAND_HIGH: f64 = 1.65;

/// Evidence quality grading displayed alongside educational PK curves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PkEvidenceQuality {
    High,
    Moderate,
    ModerateLow,
    LowHighUncertainty,
}

/// Approved Phase 2 injectable estradiol ester presets (`docs/provenance-dossier-phase2.md`).
///
/// Testosterone ester PK curves remain deferred pending primary clinical PK fit
/// verification (Decision #4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstradiolPkPreset {
    EbIm,
    EvIm,
    EcIm,
    EenIm,
    EunIm,
}

impl EstradiolPkPreset {
    /// Returns the approved phenomenological 3-compartment parameters
    /// (`d` in `(pg/mL)/mg`, `k1..k3` in `day^-1`, `active_fraction = 1.0`
    /// because clinical `d` is parameterized directly per mg of administered ester).
    #[must_use]
    pub const fn params(self) -> PkCompartmentParams {
        match self {
            Self::EbIm => PkCompartmentParams {
                k1_per_day: 0.67,
                k2_per_day: 61.5,
                k3_per_day: 4.34,
                bioavailability_over_vd: 1893.1,
                active_fraction: 1.0,
            },
            Self::EvIm => PkCompartmentParams {
                k1_per_day: 0.236,
                k2_per_day: 4.85,
                k3_per_day: 1.24,
                bioavailability_over_vd: 478.0,
                active_fraction: 1.0,
            },
            Self::EcIm => PkCompartmentParams {
                k1_per_day: 0.0825,
                k2_per_day: 3.57,
                k3_per_day: 0.669,
                bioavailability_over_vd: 246.0,
                active_fraction: 1.0,
            },
            Self::EenIm => PkCompartmentParams {
                k1_per_day: 0.119,
                k2_per_day: 0.601,
                k3_per_day: 0.402,
                bioavailability_over_vd: 191.4,
                active_fraction: 1.0,
            },
            Self::EunIm => PkCompartmentParams {
                k1_per_day: 0.01729,
                k2_per_day: 6.528,
                k3_per_day: 2.285,
                bioavailability_over_vd: 471.5,
                active_fraction: 1.0,
            },
        }
    }

    /// Evidence quality grading reflecting underlying clinical trial density.
    #[must_use]
    pub const fn evidence_quality(self) -> PkEvidenceQuality {
        match self {
            Self::EvIm | Self::EcIm => PkEvidenceQuality::High,
            Self::EbIm => PkEvidenceQuality::Moderate,
            Self::EenIm => PkEvidenceQuality::ModerateLow,
            Self::EunIm => PkEvidenceQuality::LowHighUncertainty,
        }
    }

    /// Real-world inter-individual biological variability multipliers `(low, high)`.
    #[must_use]
    pub const fn variability_band(self) -> (f64, f64) {
        match self {
            Self::EbIm | Self::EvIm | Self::EcIm => (0.60, 1.65),
            Self::EenIm => (0.55, 1.75),
            Self::EunIm => (0.50, 2.00),
        }
    }
}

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

/// Lower-triangular $3\times 3$ matrix entries `(e11, e21, e22, e31, e32, e33)`.
#[derive(Debug, Clone, Copy)]
struct LowerTri3 {
    e11: f64,
    e21: f64,
    e22: f64,
    e31: f64,
    e32: f64,
    e33: f64,
}

/// Computes $\mathbf{E}(t) = \exp(\mathbf{A}t)$ for the 3-compartment cascade
/// via scaling-and-squaring with 13th-order Taylor base ($h \cdot \max k_i \le 2^{-4}$).
fn expm_3x3_bidiagonal(k1: f64, k2: f64, k3: f64, t: f64) -> LowerTri3 {
    if t == 0.0 {
        return LowerTri3 {
            e11: 1.0,
            e21: 0.0,
            e22: 1.0,
            e31: 0.0,
            e32: 0.0,
            e33: 1.0,
        };
    }

    let max_kt = k1.max(k2).max(k3) * t;
    let s: u32 = if max_kt > 0.0625 {
        let ratio = (max_kt / 0.0625).log2().ceil();
        if ratio.is_finite() && ratio > 0.0 {
            (ratio as u32).min(60)
        } else {
            0
        }
    } else {
        0
    };

    let h = t / 2.0_f64.powi(s as i32);
    let a11 = -k1 * h;
    let a22 = -k2 * h;
    let a33 = -k3 * h;
    let a21 = k1 * h;
    let a32 = k2 * h;

    let mut m = LowerTri3 {
        e11: 1.0,
        e21: 0.0,
        e22: 1.0,
        e31: 0.0,
        e32: 0.0,
        e33: 1.0,
    };
    let mut p = m;

    for n in 1..=13_u32 {
        let inv = 1.0 / f64::from(n);
        let np11 = a11 * p.e11 * inv;
        let np21 = (a21 * p.e11 + a22 * p.e21) * inv;
        let np22 = a22 * p.e22 * inv;
        let np31 = (a32 * p.e21 + a33 * p.e31) * inv;
        let np32 = (a32 * p.e22 + a33 * p.e32) * inv;
        let np33 = a33 * p.e33 * inv;

        p = LowerTri3 {
            e11: np11,
            e21: np21,
            e22: np22,
            e31: np31,
            e32: np32,
            e33: np33,
        };

        m.e11 += p.e11;
        m.e21 += p.e21;
        m.e22 += p.e22;
        m.e31 += p.e31;
        m.e32 += p.e32;
        m.e33 += p.e33;
    }

    for _ in 0..s {
        let nm11 = m.e11 * m.e11;
        let nm21 = m.e21 * m.e11 + m.e22 * m.e21;
        let nm22 = m.e22 * m.e22;
        let nm31 = m.e31 * m.e11 + m.e32 * m.e21 + m.e33 * m.e31;
        let nm32 = m.e32 * m.e22 + m.e33 * m.e32;
        let nm33 = m.e33 * m.e33;
        m = LowerTri3 {
            e11: nm11,
            e21: nm21,
            e22: nm22,
            e31: nm31,
            e32: nm32,
            e33: nm33,
        };
    }

    // Clamp numerical underflow noise below 0.0 while preserving exact positivity.
    LowerTri3 {
        e11: m.e11.max(0.0),
        e21: m.e21.max(0.0),
        e22: m.e22.max(0.0),
        e31: m.e31.max(0.0),
        e32: m.e32.max(0.0),
        e33: m.e33.max(0.0),
    }
}

fn evaluate_curve_with_band(
    params: &PkCompartmentParams,
    query: &PkScheduleQuery,
    band_low: f64,
    band_high: f64,
) -> Result<PkCurveOutput, SafetyError> {
    let k1 = validate_positive_finite(params.k1_per_day, "k1_per_day")?;
    let k2 = validate_positive_finite(params.k2_per_day, "k2_per_day")?;
    let k3 = validate_positive_finite(params.k3_per_day, "k3_per_day")?;
    let bv = validate_positive_finite(params.bioavailability_over_vd, "bioavailability_over_vd")?;
    let active_frac = validate_positive_finite(params.active_fraction, "active_fraction")?;
    let dose_mg = validate_non_negative_finite(query.dose_mg)?;
    let tau = validate_positive_finite(query.interval_days, "interval_days")?;

    let scale = bv * active_frac;
    let cycle_mean = (scale * dose_mg) / (k3 * tau);
    if !scale.is_finite() || !cycle_mean.is_finite() {
        return Err(SafetyError::OverflowOrNonFiniteResult);
    }

    // Precompute exact periodic steady-state initial state x_ss(0+) if requested.
    let ss_init = if query.steady_state {
        let e_tau = expm_3x3_bidiagonal(k1, k2, k3, tau);
        let d1 = -(-k1 * tau).exp_m1();
        let d2 = -(-k2 * tau).exp_m1();
        let d3 = -(-k3 * tau).exp_m1();
        if d1 <= 0.0 || d2 <= 0.0 || d3 <= 0.0 {
            return Err(SafetyError::OverflowOrNonFiniteResult);
        }
        let x1_0 = dose_mg / d1;
        let x2_0 = (e_tau.e21 * x1_0) / d2;
        let x3_0 = (e_tau.e31 * x1_0 + e_tau.e32 * x2_0) / d3;
        if !x1_0.is_finite() || !x2_0.is_finite() || !x3_0.is_finite() {
            return Err(SafetyError::OverflowOrNonFiniteResult);
        }
        Some((x1_0, x2_0, x3_0))
    } else {
        None
    };

    let mut points = Vec::with_capacity(query.sample_times_days.len());
    for &raw_t in &query.sample_times_days {
        let t = validate_non_negative_finite(raw_t)?;
        let median = if let Some((x1_0, x2_0, x3_0)) = ss_init {
            let t_mod = (t - tau * (t / tau).floor()).clamp(0.0, tau);
            let m = expm_3x3_bidiagonal(k1, k2, k3, t_mod);
            let x3_t = m.e31 * x1_0 + m.e32 * x2_0 + m.e33 * x3_0;
            (scale * x3_t).max(0.0)
        } else {
            let m = expm_3x3_bidiagonal(k1, k2, k3, t);
            (scale * dose_mg * m.e31).max(0.0)
        };

        let low = median * band_low;
        let high = median * band_high;
        if !median.is_finite() || !low.is_finite() || !high.is_finite() {
            return Err(SafetyError::OverflowOrNonFiniteResult);
        }

        points.push(PkPoint {
            time_days: t,
            median_concentration: median,
            low_band_concentration: low,
            high_band_concentration: high,
        });
    }

    Ok(PkCurveOutput {
        points,
        cycle_mean_concentration: cycle_mean,
    })
}

/// Evaluates an educational 3-compartment PK curve from arbitrary validated
/// caller-supplied rate parameters using the default biological variability band.
pub fn evaluate_three_compartment_curve(
    params: &PkCompartmentParams,
    query: &PkScheduleQuery,
) -> Result<PkCurveOutput, SafetyError> {
    evaluate_curve_with_band(params, query, DEFAULT_BAND_LOW, DEFAULT_BAND_HIGH)
}

/// Evaluates an educational 3-compartment PK curve for one of the five approved
/// injectable estradiol ester presets with its preset-specific biological spread.
pub fn evaluate_estradiol_preset_curve(
    preset: EstradiolPkPreset,
    query: &PkScheduleQuery,
) -> Result<PkCurveOutput, SafetyError> {
    let params = preset.params();
    let (low, high) = preset.variability_band();
    evaluate_curve_with_band(&params, query, low, high)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn validates_structural_pk_domains() {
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
    }

    #[test]
    fn matches_estrannaise_secondary_benchmark_across_all_five_presets() {
        // Cross-check all 5 presets against the distinct-rate analytical steady-state
        // Bateman formula (matching MIT estrannaise.js `e2SteadyState3C`) at 500 points.
        let cases = [
            (EstradiolPkPreset::EbIm, 2.0, 3.5),
            (EstradiolPkPreset::EvIm, 4.0, 5.0),
            (EstradiolPkPreset::EenIm, 5.0, 7.0),
            (EstradiolPkPreset::EcIm, 5.0, 7.0),
            (EstradiolPkPreset::EunIm, 25.0, 28.0),
        ];

        for (preset, dose_mg, interval_days) in cases {
            let p = preset.params();
            let d = p.bioavailability_over_vd;
            let (k1, k2, k3) = (p.k1_per_day, p.k2_per_day, p.k3_per_day);
            let expected_mean = (d * dose_mg) / (k3 * interval_days);

            let n = 500_usize;
            let dt = interval_days / (n as f64);
            let sample_times_days: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dt).collect();
            let out = evaluate_estradiol_preset_curve(
                preset,
                &PkScheduleQuery {
                    dose_mg,
                    interval_days,
                    sample_times_days,
                    steady_state: true,
                },
            )
            .unwrap();

            assert!((out.cycle_mean_concentration - expected_mean).abs() / expected_mean < 1e-14);

            // Pointwise cross-validation against closed-form distinct-rate Bateman steady state
            let mut max_rel_diff = 0.0_f64;
            for pt in &out.points {
                let t = pt.time_days;
                let ref_val = dose_mg
                    * d
                    * k1
                    * k2
                    * ((-k1 * t).exp()
                        / (1.0 - (-k1 * interval_days).exp())
                        / (k1 - k2)
                        / (k1 - k3)
                        - (-k2 * t).exp()
                            / (1.0 - (-k2 * interval_days).exp())
                            / (k1 - k2)
                            / (k2 - k3)
                        + (-k3 * t).exp()
                            / (1.0 - (-k3 * interval_days).exp())
                            / (k1 - k3)
                            / (k2 - k3));
                let rel = (pt.median_concentration - ref_val).abs() / ref_val.abs().max(1e-12);
                max_rel_diff = max_rel_diff.max(rel);
            }
            assert!(
                max_rel_diff < 1e-11,
                "max_rel_diff={max_rel_diff} for {preset:?}"
            );

            let numeric_mean: f64 = out
                .points
                .iter()
                .map(|pt| pt.median_concentration)
                .sum::<f64>()
                / (n as f64);
            assert!(
                (numeric_mean - out.cycle_mean_concentration).abs() / out.cycle_mean_concentration
                    < 1e-5,
                "mass conservation failed for {preset:?}: numeric={numeric_mean}, analytical={}",
                out.cycle_mean_concentration
            );

            let (low_mul, high_mul) = preset.variability_band();
            for pt in &out.points {
                assert!(pt.median_concentration >= 0.0);
                assert!(
                    (pt.low_band_concentration - pt.median_concentration * low_mul).abs() < 1e-9
                );
                assert!(
                    (pt.high_band_concentration - pt.median_concentration * high_mul).abs() < 1e-9
                );
            }
        }
    }

    #[test]
    fn handles_confluent_and_near_confluent_rate_constants_without_cancellation() {
        let confluent_cases = [
            (0.5, 0.5, 0.5),
            (0.5, 0.5 + 1e-12, 1.2),
            (0.2, 1.0, 1.0 + 1e-12),
            (0.8, 0.8 + 1e-14, 0.8 + 2e-14),
        ];

        for (k1, k2, k3) in confluent_cases {
            let params = PkCompartmentParams {
                k1_per_day: k1,
                k2_per_day: k2,
                k3_per_day: k3,
                bioavailability_over_vd: 400.0,
                active_fraction: 1.0,
            };
            let n = 400_usize;
            let tau = 7.0;
            let dt = tau / (n as f64);
            let times: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dt).collect();
            let out = evaluate_three_compartment_curve(
                &params,
                &PkScheduleQuery {
                    dose_mg: 4.0,
                    interval_days: tau,
                    sample_times_days: times,
                    steady_state: true,
                },
            )
            .unwrap();

            let numeric_mean: f64 = out
                .points
                .iter()
                .map(|p| p.median_concentration)
                .sum::<f64>()
                / (n as f64);
            assert!(numeric_mean.is_finite() && numeric_mean > 0.0);
            assert!(
                (numeric_mean - out.cycle_mean_concentration).abs() / out.cycle_mean_concentration
                    < 1e-4,
                "confluent conservation failed for ({k1},{k2},{k3}): numeric={numeric_mean}, expected={}",
                out.cycle_mean_concentration
            );
        }
    }

    proptest! {
        #[test]
        fn periodic_steady_state_conserves_mass_across_arbitrary_rates(
            k1 in 0.02_f64..10.0_f64,
            k2 in 0.02_f64..10.0_f64,
            k3 in 0.02_f64..10.0_f64,
            dose in 0.5_f64..50.0_f64,
            tau in 1.0_f64..28.0_f64,
        ) {
            let params = PkCompartmentParams {
                k1_per_day: k1,
                k2_per_day: k2,
                k3_per_day: k3,
                bioavailability_over_vd: 300.0,
                active_fraction: 1.0,
            };
            let n = 2000_usize;
            let dt = tau / (n as f64);
            let times: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dt).collect();
            let out = evaluate_three_compartment_curve(
                &params,
                &PkScheduleQuery {
                    dose_mg: dose,
                    interval_days: tau,
                    sample_times_days: times,
                    steady_state: true,
                },
            ).unwrap();

            for p in &out.points {
                prop_assert!(p.median_concentration.is_finite() && p.median_concentration >= 0.0);
                prop_assert!(p.low_band_concentration <= p.median_concentration);
                prop_assert!(p.high_band_concentration >= p.median_concentration);
            }
            let numeric_mean: f64 = out.points.iter().map(|p| p.median_concentration).sum::<f64>() / (n as f64);
            let rel_err = (numeric_mean - out.cycle_mean_concentration).abs() / out.cycle_mean_concentration;
            prop_assert!(rel_err < 1e-2, "rel_err={rel_err} for k=({k1},{k2},{k3}), tau={tau}");
        }
    }
}
