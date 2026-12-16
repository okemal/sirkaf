//! Deterministic vial concentration, syringe draw-volume, dead-space, ester
//! molecular-weight, and 10x decimal-error guard calculations.
//!
//! All ester molecular weights use exact **IUPAC 2021** conventional atomic
//! weights verified against PubChem CIDs (`docs/provenance-dossier-phase2.md`).

use serde::{Deserialize, Serialize};

use crate::error::SafetyError;
use crate::labs::{
    validate_non_negative_finite, validate_positive_finite, ESTRADIOL_MW_G_PER_MOL,
    TESTOSTERONE_MW_G_PER_MOL,
};

/// Single-site volume threshold above which a non-prescriptive high-volume
/// review prompt is displayed (mL).
pub const HIGH_INJECTION_VOLUME_REVIEW_ML: f64 = 1.0;
/// Single-site volume threshold above which a possible 10x decimal-error typo
/// warning is displayed (mL).
pub const TENFOLD_TYPO_GUARD_ML: f64 = 2.0;

/// Approved PubChem / IUPAC 2021 hormone & ester catalog for active-fraction
/// molecular-weight calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HormoneEster {
    FreeEstradiol,
    EstradiolBenzoate,
    EstradiolValerate,
    EstradiolEnanthate,
    EstradiolCypionate,
    EstradiolUndecylate,
    FreeTestosterone,
    TestosteronePropionate,
    TestosteroneEnanthate,
    TestosteroneCypionate,
    TestosteroneUndecanoate,
}

impl HormoneEster {
    /// Verified PubChem Compound ID (CID).
    #[must_use]
    pub const fn pubchem_cid(self) -> u32 {
        match self {
            Self::FreeEstradiol => 5_757,
            Self::EstradiolBenzoate => 222_757,
            Self::EstradiolValerate => 13_791,
            Self::EstradiolEnanthate => 21_070,
            Self::EstradiolCypionate => 9_403,
            Self::EstradiolUndecylate => 19_135,
            Self::FreeTestosterone => 6_013,
            Self::TestosteronePropionate => 5_995,
            Self::TestosteroneEnanthate => 9_416,
            Self::TestosteroneCypionate => 441_404,
            Self::TestosteroneUndecanoate => 65_157,
        }
    }

    /// Exact IUPAC 2021 molar mass in `g/mol` computed from the verified
    /// PubChem molecular formula.
    #[must_use]
    pub const fn molar_mass_g_per_mol(self) -> f64 {
        match self {
            Self::FreeEstradiol => ESTRADIOL_MW_G_PER_MOL, // C18H24O2 = 272.388
            Self::EstradiolBenzoate => 376.496,            // C25H28O3
            Self::EstradiolValerate => 356.506,            // C23H32O3
            Self::EstradiolEnanthate => 384.560,           // C25H36O3
            Self::EstradiolCypionate => 396.571,           // C26H36O3
            Self::EstradiolUndecylate => 440.668,          // C29H44O3
            Self::FreeTestosterone => TESTOSTERONE_MW_G_PER_MOL, // C19H28O2 = 288.431
            Self::TestosteronePropionate => 344.495,       // C22H32O3
            Self::TestosteroneEnanthate => 400.603,        // C26H40O3
            Self::TestosteroneCypionate => 412.614,        // C27H40O3
            Self::TestosteroneUndecanoate => 456.711,      // C30H48O3
        }
    }

    /// Molar mass of the parent active hormone (`E2` or `T`) in `g/mol`.
    #[must_use]
    pub const fn parent_molar_mass_g_per_mol(self) -> f64 {
        match self {
            Self::FreeEstradiol
            | Self::EstradiolBenzoate
            | Self::EstradiolValerate
            | Self::EstradiolEnanthate
            | Self::EstradiolCypionate
            | Self::EstradiolUndecylate => ESTRADIOL_MW_G_PER_MOL,
            Self::FreeTestosterone
            | Self::TestosteronePropionate
            | Self::TestosteroneEnanthate
            | Self::TestosteroneCypionate
            | Self::TestosteroneUndecanoate => TESTOSTERONE_MW_G_PER_MOL,
        }
    }

    /// Fraction of ester mass corresponding to active free hormone (`M_parent / M_ester`).
    #[must_use]
    pub fn active_mass_fraction(self) -> f64 {
        self.parent_molar_mass_g_per_mol() / self.molar_mass_g_per_mol()
    }
}

/// Typical syringe hub dead-space presets for vial-longevity estimation (mL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyringeDeadSpacePreset {
    FixedNeedleInsulin,
    LowDeadSpaceDetachable,
    StandardLuerLock,
}

impl SyringeDeadSpacePreset {
    /// Representative hub dead-space volume in `mL`.
    #[must_use]
    pub const fn typical_dead_space_ml(self) -> f64 {
        match self {
            Self::FixedNeedleInsulin => 0.008,
            Self::LowDeadSpaceDetachable => 0.025,
            Self::StandardLuerLock => 0.080,
        }
    }
}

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

/// Computes syringe draw volume, dead-space consumption, optional active
/// hormone equivalent, and 10x decimal-error guard from user inputs.
pub fn compute_injection_volume(input: &VolumeCalcInput) -> Result<VolumeCalcOutput, SafetyError> {
    let dose_mg = validate_non_negative_finite(input.desired_dose_mg)?;
    let conc_mg_per_ml =
        validate_positive_finite(input.concentration_mg_per_ml, "concentration_mg_per_ml")?;
    let dead_space_ml = validate_non_negative_finite(input.dead_space_ml)?;

    let active_hormone_equivalent_mg = match input.active_molecular_weight_ratio {
        Some(ratio) => {
            let valid_ratio = validate_positive_finite(ratio, "active_molecular_weight_ratio")?;
            let active = dose_mg * valid_ratio;
            if !active.is_finite() {
                return Err(SafetyError::OverflowOrNonFiniteResult);
            }
            Some(active)
        }
        None => None,
    };

    let draw_volume_ml = dose_mg / conc_mg_per_ml;
    let total_vial_consumption_ml = draw_volume_ml + dead_space_ml;
    if !draw_volume_ml.is_finite() || !total_vial_consumption_ml.is_finite() {
        return Err(SafetyError::OverflowOrNonFiniteResult);
    }

    let alert = if draw_volume_ml > TENFOLD_TYPO_GUARD_ML {
        TypoGuardAlert::PossibleTenfoldDecimalError
    } else if draw_volume_ml > HIGH_INJECTION_VOLUME_REVIEW_ML {
        TypoGuardAlert::HighInjectionVolumeReview
    } else {
        TypoGuardAlert::None
    };

    Ok(VolumeCalcOutput {
        draw_volume_ml,
        total_vial_consumption_ml,
        active_hormone_equivalent_mg,
        alert,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ester_mass_fractions_match_iupac_2021_dossier() {
        assert!((HormoneEster::FreeEstradiol.active_mass_fraction() - 1.0).abs() < 1e-12);
        assert!((HormoneEster::EstradiolValerate.active_mass_fraction() - 0.764049).abs() < 1e-6);
        assert!((HormoneEster::EstradiolEnanthate.active_mass_fraction() - 0.708311).abs() < 1e-6);
        assert!((HormoneEster::EstradiolCypionate.active_mass_fraction() - 0.686858).abs() < 1e-6);
        assert!((HormoneEster::EstradiolUndecylate.active_mass_fraction() - 0.618125).abs() < 1e-6);
        assert!(
            (HormoneEster::TestosteroneEnanthate.active_mass_fraction() - 0.719992).abs() < 1e-6
        );
        assert!(
            (HormoneEster::TestosteroneCypionate.active_mass_fraction() - 0.699033).abs() < 1e-6
        );
        assert!(
            (HormoneEster::TestosteroneUndecanoate.active_mass_fraction() - 0.631539).abs() < 1e-6
        );
    }

    #[test]
    fn computes_draw_volume_dead_space_and_typo_guards() {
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

        // Normal draw: 4 mg of 40 mg/mL EV = 0.10 mL
        let normal = compute_injection_volume(&VolumeCalcInput {
            desired_dose_mg: 4.0,
            concentration_mg_per_ml: 40.0,
            dead_space_ml: SyringeDeadSpacePreset::LowDeadSpaceDetachable.typical_dead_space_ml(),
            active_molecular_weight_ratio: Some(
                HormoneEster::EstradiolValerate.active_mass_fraction(),
            ),
        })
        .unwrap();
        assert!((normal.draw_volume_ml - 0.10).abs() < 1e-12);
        assert!((normal.total_vial_consumption_ml - 0.125).abs() < 1e-12);
        assert!(
            (normal.active_hormone_equivalent_mg.unwrap() - 4.0 * (272.388 / 356.506)).abs()
                < 1e-12
        );
        assert_eq!(normal.alert, TypoGuardAlert::None);

        // High volume review: 1.5 mL
        let review = compute_injection_volume(&VolumeCalcInput {
            desired_dose_mg: 30.0,
            concentration_mg_per_ml: 20.0,
            dead_space_ml: 0.05,
            active_molecular_weight_ratio: None,
        })
        .unwrap();
        assert_eq!(review.alert, TypoGuardAlert::HighInjectionVolumeReview);

        // 10x typo error: 40 mg instead of 4 mg in 10 mg/mL vial = 4.0 mL
        let typo = compute_injection_volume(&VolumeCalcInput {
            desired_dose_mg: 40.0,
            concentration_mg_per_ml: 10.0,
            dead_space_ml: 0.025,
            active_molecular_weight_ratio: None,
        })
        .unwrap();
        assert_eq!(typo.alert, TypoGuardAlert::PossibleTenfoldDecimalError);
    }

    proptest! {
        #[test]
        fn total_consumption_always_exceeds_draw_by_dead_space(
            dose in 0.0_f64..1000.0_f64,
            conc in 0.1_f64..500.0_f64,
            dead in 0.0_f64..0.5_f64,
        ) {
            let out = compute_injection_volume(&VolumeCalcInput {
                desired_dose_mg: dose,
                concentration_mg_per_ml: conc,
                dead_space_ml: dead,
                active_molecular_weight_ratio: None,
            }).unwrap();
            prop_assert!(out.draw_volume_ml >= 0.0);
            prop_assert!(out.total_vial_consumption_ml >= out.draw_volume_ml);
            prop_assert!(((out.total_vial_consumption_ml - out.draw_volume_ml) - dead).abs() < 1e-9);
        }
    }
}
