//! Deterministic clinical SI laboratory unit conversions and numeric guards.
//!
//! All small-molecule molar masses use exact **IUPAC 2021** conventional atomic
//! weights verified against PubChem CIDs (`docs/provenance-dossier-phase2.md`):
//! - Estradiol (`C18H24O2`, CID 5757): `272.388 g/mol`
//! - Testosterone (`C19H28O2`, CID 6013): `288.431 g/mol`
//! - Dihydrotestosterone (`C19H30O2`, CID 10635): `290.447 g/mol`
//! - Creatinine (`C4H7N3O`, CID 588): `113.120 g/mol`
//! - Hemoglobin monomer: `16_114.5 g/mol`
//! - Prolactin: WHO 3rd International Standard `84/500` (`21.2 mIU/L per ng/mL`)

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;

/// Exact IUPAC 2021 molar mass of 17beta-estradiol (`C18H24O2`, PubChem CID 5757) in g/mol.
pub const ESTRADIOL_MW_G_PER_MOL: f64 = 272.388;
/// Exact IUPAC 2021 molar mass of testosterone (`C19H28O2`, PubChem CID 6013) in g/mol.
pub const TESTOSTERONE_MW_G_PER_MOL: f64 = 288.431;
/// Exact IUPAC 2021 molar mass of dihydrotestosterone (`C19H30O2`, PubChem CID 10635) in g/mol.
pub const DHT_MW_G_PER_MOL: f64 = 290.447;
/// Exact IUPAC 2021 molar mass of creatinine (`C4H7N3O`, PubChem CID 588) in g/mol.
pub const CREATININE_MW_G_PER_MOL: f64 = 113.120;
/// ICSH standard hemoglobin monomer molar mass in g/mol.
pub const HEMOGLOBIN_MONOMER_MW_G_PER_MOL: f64 = 16_114.5;
/// WHO 3rd International Standard 84/500 prolactin conversion (`mIU/L` per `ng/mL`).
pub const PROLACTIN_WHO_84_500_MIU_PER_L_PER_NG_PER_ML: f64 = 21.2;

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

impl LabAnalyte {
    /// Returns a human-readable snake_case identifier for diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Estradiol => "estradiol",
            Self::Testosterone => "testosterone",
            Self::Prolactin => "prolactin",
            Self::Shbg => "shbg",
            Self::Lh => "lh",
            Self::Fsh => "fsh",
            Self::Dht => "dht",
            Self::Hematocrit => "hematocrit",
            Self::Hemoglobin => "hemoglobin",
            Self::Potassium => "potassium",
            Self::Creatinine => "creatinine",
            Self::Alt => "alt",
            Self::Ast => "ast",
        }
    }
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
    MiuPerL,
    IuPerL,
    UiuPerMl,
    MeqPerL,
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
    /// `true` when assay-specific calibration caveats apply (e.g., Prolactin WHO 3rd IS 84/500).
    pub assay_calibration_dependent: bool,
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

/// Returns the multiplicative factor converting 1 unit of `unit` into the
/// analyte's canonical conventional reference unit, or `None` if incompatible.
fn to_canonical_factor(analyte: LabAnalyte, unit: LabUnit) -> Option<f64> {
    match analyte {
        // Canonical: pg/mL
        LabAnalyte::Estradiol => match unit {
            LabUnit::PgPerMl => Some(1.0),
            LabUnit::PmolPerL => Some(ESTRADIOL_MW_G_PER_MOL / 1000.0),
            _ => None,
        },
        // Canonical: ng/dL
        LabAnalyte::Testosterone => match unit {
            LabUnit::NgPerDl => Some(1.0),
            LabUnit::NgPerMl => Some(100.0),
            LabUnit::NmolPerL => Some(TESTOSTERONE_MW_G_PER_MOL / 10.0),
            _ => None,
        },
        // Canonical: ng/dL
        LabAnalyte::Dht => match unit {
            LabUnit::NgPerDl => Some(1.0),
            LabUnit::PgPerMl => Some(0.1),
            LabUnit::NmolPerL => Some(DHT_MW_G_PER_MOL / 10.0),
            LabUnit::PmolPerL => Some(DHT_MW_G_PER_MOL / 10_000.0),
            _ => None,
        },
        // Canonical: ng/mL (WHO 3rd IS 84/500: 1 ng/mL = 21.2 mIU/L = 21.2 uIU/mL)
        LabAnalyte::Prolactin => match unit {
            LabUnit::NgPerMl => Some(1.0),
            LabUnit::MiuPerL | LabUnit::UiuPerMl => {
                Some(1.0 / PROLACTIN_WHO_84_500_MIU_PER_L_PER_NG_PER_ML)
            }
            _ => None,
        },
        // Canonical: mg/dL
        LabAnalyte::Creatinine => match unit {
            LabUnit::MgPerDl => Some(1.0),
            LabUnit::UmolPerL => Some(CREATININE_MW_G_PER_MOL / 10_000.0),
            _ => None,
        },
        // Canonical: mmol/L (monovalent K+: 1 mEq/L == 1 mmol/L)
        LabAnalyte::Potassium => match unit {
            LabUnit::MmolPerL | LabUnit::MeqPerL => Some(1.0),
            _ => None,
        },
        // Canonical: percent (%)
        LabAnalyte::Hematocrit => match unit {
            LabUnit::Percent => Some(1.0),
            LabUnit::Proportion => Some(100.0),
            _ => None,
        },
        // Canonical: g/dL
        LabAnalyte::Hemoglobin => match unit {
            LabUnit::GPerDl => Some(1.0),
            LabUnit::GPerL => Some(0.1),
            LabUnit::MmolPerL => Some(HEMOGLOBIN_MONOMER_MW_G_PER_MOL / 10_000.0),
            _ => None,
        },
        // Canonical: IU/L (1 mIU/mL == 1 IU/L)
        LabAnalyte::Lh | LabAnalyte::Fsh => match unit {
            LabUnit::IuPerL | LabUnit::MiuPerMl => Some(1.0),
            _ => None,
        },
        // Canonical: nmol/L
        LabAnalyte::Shbg => match unit {
            LabUnit::NmolPerL => Some(1.0),
            _ => None,
        },
        // Canonical: U/L
        LabAnalyte::Alt | LabAnalyte::Ast => match unit {
            LabUnit::UPerL => Some(1.0),
            _ => None,
        },
    }
}

/// Evaluates non-diagnostic typo/unit-mismatch bounds in the analyte's canonical unit.
fn evaluate_sanity_notice(analyte: LabAnalyte, canonical_value: f64) -> SanityNotice {
    let extreme = match analyte {
        LabAnalyte::Estradiol => canonical_value > 2_000.0,
        LabAnalyte::Testosterone => canonical_value > 2_000.0,
        LabAnalyte::Dht => canonical_value > 300.0,
        LabAnalyte::Prolactin => canonical_value > 200.0,
        LabAnalyte::Creatinine => canonical_value > 10.0,
        LabAnalyte::Potassium => canonical_value < 2.0 || canonical_value > 7.5,
        LabAnalyte::Hematocrit => canonical_value < 15.0 || canonical_value > 70.0,
        LabAnalyte::Hemoglobin => canonical_value < 5.0 || canonical_value > 25.0,
        LabAnalyte::Lh | LabAnalyte::Fsh => canonical_value > 200.0,
        LabAnalyte::Shbg => canonical_value > 500.0,
        LabAnalyte::Alt | LabAnalyte::Ast => canonical_value > 1_000.0,
    };

    if extreme {
        SanityNotice::ExtremeValueCheckUnit
    } else {
        SanityNotice::None
    }
}

/// Returns all supported measurement units for `analyte` in conventional-first
/// presentation order for UI unit pickers.
#[must_use]
pub fn supported_units_for_analyte(analyte: LabAnalyte) -> Vec<LabUnit> {
    match analyte {
        LabAnalyte::Estradiol => vec![LabUnit::PgPerMl, LabUnit::PmolPerL],
        LabAnalyte::Testosterone => vec![LabUnit::NgPerDl, LabUnit::NgPerMl, LabUnit::NmolPerL],
        LabAnalyte::Prolactin => vec![LabUnit::NgPerMl, LabUnit::MiuPerL, LabUnit::UiuPerMl],
        LabAnalyte::Shbg => vec![LabUnit::NmolPerL],
        LabAnalyte::Lh | LabAnalyte::Fsh => vec![LabUnit::IuPerL, LabUnit::MiuPerMl],
        LabAnalyte::Dht => vec![
            LabUnit::NgPerDl,
            LabUnit::PgPerMl,
            LabUnit::NmolPerL,
            LabUnit::PmolPerL,
        ],
        LabAnalyte::Hematocrit => vec![LabUnit::Percent, LabUnit::Proportion],
        LabAnalyte::Hemoglobin => vec![LabUnit::GPerDl, LabUnit::GPerL, LabUnit::MmolPerL],
        LabAnalyte::Potassium => vec![LabUnit::MmolPerL, LabUnit::MeqPerL],
        LabAnalyte::Creatinine => vec![LabUnit::MgPerDl, LabUnit::UmolPerL],
        LabAnalyte::Alt | LabAnalyte::Ast => vec![LabUnit::UPerL],
    }
}

/// Converts a clinical laboratory value deterministically between SI and
/// conventional units using approved IUPAC 2021 molar masses.
pub fn convert_lab_value(
    analyte: LabAnalyte,
    value: f64,
    from: LabUnit,
    to: LabUnit,
) -> Result<LabConversionResult, SafetyError> {
    let clean_value = validate_non_negative_finite(value)?;
    let from_factor = to_canonical_factor(analyte, from).ok_or(SafetyError::IncompatibleUnits {
        analyte: analyte.as_str(),
    })?;
    let to_factor = to_canonical_factor(analyte, to).ok_or(SafetyError::IncompatibleUnits {
        analyte: analyte.as_str(),
    })?;

    let canonical_value = clean_value * from_factor;
    if !canonical_value.is_finite() {
        return Err(SafetyError::OverflowOrNonFiniteResult);
    }

    let converted = if from == to {
        clean_value
    } else {
        canonical_value / to_factor
    };
    if !converted.is_finite() {
        return Err(SafetyError::OverflowOrNonFiniteResult);
    }

    Ok(LabConversionResult {
        value: converted,
        from_unit: from,
        to_unit: to,
        sanity_notice: evaluate_sanity_notice(analyte, canonical_value),
        assay_calibration_dependent: analyte == LabAnalyte::Prolactin,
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
    fn converts_exact_iupac2021_e2_t_dht_prolactin_and_safety_labs() {
        // Estradiol: 1 pg/mL = 1000 / 272.388 pmol/L ≈ 3.67123368 pmol/L
        let e2 = convert_lab_value(
            LabAnalyte::Estradiol,
            100.0,
            LabUnit::PgPerMl,
            LabUnit::PmolPerL,
        )
        .unwrap();
        assert!((e2.value - 100_000.0 / 272.388).abs() < 1e-10);
        assert_eq!(e2.sanity_notice, SanityNotice::None);
        assert!(!e2.assay_calibration_dependent);

        // Testosterone: 100 ng/dL = 1000 / 288.431 nmol/L ≈ 3.4670337 nmol/L
        let t = convert_lab_value(
            LabAnalyte::Testosterone,
            100.0,
            LabUnit::NgPerDl,
            LabUnit::NmolPerL,
        )
        .unwrap();
        assert!((t.value - 1_000.0 / 288.431).abs() < 1e-10);
        assert_eq!(t.sanity_notice, SanityNotice::None);

        // Prolactin WHO 3rd IS 84/500: 10 ng/mL = 212 mIU/L with calibration notice
        let prl = convert_lab_value(
            LabAnalyte::Prolactin,
            10.0,
            LabUnit::NgPerMl,
            LabUnit::MiuPerL,
        )
        .unwrap();
        assert!((prl.value - 212.0).abs() < 1e-12);
        assert!(prl.assay_calibration_dependent);

        // Creatinine: 1.0 mg/dL = 10_000 / 113.120 umol/L ≈ 88.4017 umol/L
        let cr = convert_lab_value(
            LabAnalyte::Creatinine,
            1.0,
            LabUnit::MgPerDl,
            LabUnit::UmolPerL,
        )
        .unwrap();
        assert!((cr.value - 10_000.0 / 113.120).abs() < 1e-10);

        // Hematocrit: 45% <-> 0.45 proportion
        let hct = convert_lab_value(
            LabAnalyte::Hematocrit,
            45.0,
            LabUnit::Percent,
            LabUnit::Proportion,
        )
        .unwrap();
        assert!((hct.value - 0.45).abs() < 1e-12);
        assert_eq!(hct.sanity_notice, SanityNotice::None);

        // Extreme typo prompt: 2500 pg/mL E2 triggers ExtremeValueCheckUnit
        let extreme_e2 = convert_lab_value(
            LabAnalyte::Estradiol,
            2500.0,
            LabUnit::PgPerMl,
            LabUnit::PmolPerL,
        )
        .unwrap();
        assert_eq!(
            extreme_e2.sanity_notice,
            SanityNotice::ExtremeValueCheckUnit
        );
    }

    #[test]
    fn supported_units_match_each_analyte_conversion_table() {
        let e2_units = supported_units_for_analyte(LabAnalyte::Estradiol);
        assert_eq!(e2_units, vec![LabUnit::PgPerMl, LabUnit::PmolPerL]);
        let t_units = supported_units_for_analyte(LabAnalyte::Testosterone);
        assert_eq!(
            t_units,
            vec![LabUnit::NgPerDl, LabUnit::NgPerMl, LabUnit::NmolPerL]
        );
        assert_eq!(
            supported_units_for_analyte(LabAnalyte::Potassium),
            vec![LabUnit::MmolPerL, LabUnit::MeqPerL]
        );
        assert_eq!(
            supported_units_for_analyte(LabAnalyte::Lh),
            vec![LabUnit::IuPerL, LabUnit::MiuPerMl]
        );
        assert_eq!(
            supported_units_for_analyte(LabAnalyte::Alt),
            vec![LabUnit::UPerL]
        );
        assert!(!supported_units_for_analyte(LabAnalyte::Estradiol).contains(&LabUnit::NmolPerL));
    }

    #[test]
    fn rejects_incompatible_unit_pairs() {
        assert_eq!(
            convert_lab_value(
                LabAnalyte::Estradiol,
                100.0,
                LabUnit::PgPerMl,
                LabUnit::NmolPerL
            ),
            Err(SafetyError::IncompatibleUnits {
                analyte: "estradiol"
            })
        );
        assert_eq!(
            convert_lab_value(
                LabAnalyte::Potassium,
                4.2,
                LabUnit::MgPerDl,
                LabUnit::MmolPerL
            ),
            Err(SafetyError::IncompatibleUnits {
                analyte: "potassium"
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

        #[test]
        fn estradiol_and_testosterone_si_round_trips_accurately(v in 0.01_f64..10_000.0_f64) {
            let to_pmol = convert_lab_value(LabAnalyte::Estradiol, v, LabUnit::PgPerMl, LabUnit::PmolPerL).unwrap();
            let back_pg = convert_lab_value(LabAnalyte::Estradiol, to_pmol.value, LabUnit::PmolPerL, LabUnit::PgPerMl).unwrap();
            prop_assert!((back_pg.value - v).abs() / v < 1e-12);

            let to_nmol = convert_lab_value(LabAnalyte::Testosterone, v, LabUnit::NgPerDl, LabUnit::NmolPerL).unwrap();
            let back_ng = convert_lab_value(LabAnalyte::Testosterone, to_nmol.value, LabUnit::NmolPerL, LabUnit::NgPerDl).unwrap();
            prop_assert!((back_ng.value - v).abs() / v < 1e-12);
        }
    }
}
