//! Thin Mozilla UniFFI shim for Kotlin (Alpha) and Swift (Beta).
//!
//! # Safety Contract
//! - Zero hand-written FFI pointer manipulation or business logic here.
//! - `#![forbid(unsafe_code)]` is intentionally omitted strictly because
//!   `uniffi::setup_scaffolding!()` expands macro-generated glue inside this
//!   crate (`AGENTS.md` §5). All pure-logic crates enforce forbid-level safety.

use std::path::Path;
use std::sync::Arc;

use sirkaf_core::calculators as calc;
use sirkaf_core::offline::{OfflinePack, OfflineSearchQuery};
use sirkaf_core::{import_verified_pack_files, route_guarded_query, screen_query_red_flags};

pub mod types;
pub use types::*;

uniffi::setup_scaffolding!("sirkaf");

/// Returns the active Sirkaf knowledge-pack SQLite schema version.
#[uniffi::export]
#[must_use]
pub fn sirkaf_kb_schema_version() -> u32 {
    sirkaf_core::core_schema_version()
}

/// Reports whether the optional `rag-https` transport feature is compiled into
/// this native library (`false` for the air-gapped `offline` APK flavor).
#[uniffi::export]
#[must_use]
pub fn sirkaf_is_rag_https_compiled() -> bool {
    sirkaf_core::RAG_HTTPS_COMPILED
}

/// Read-only handle to an opened knowledge pack, exposed to Kotlin as
/// `SirkafOfflineKb` and called on `Dispatchers.IO`.
#[derive(uniffi::Object)]
pub struct SirkafOfflineKb {
    inner: OfflinePack,
}

impl std::fmt::Debug for SirkafOfflineKb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SirkafOfflineKb")
            .field("info", &self.inner.info())
            .finish()
    }
}

#[uniffi::export]
impl SirkafOfflineKb {
    /// Opens an on-disk `.pack` read-only and validates pack metadata.
    #[uniffi::constructor]
    pub fn open(pack_path: String) -> Result<Arc<Self>, SirkafFfiError> {
        let inner = OfflinePack::open(Path::new(&pack_path))?;
        Ok(Arc::new(Self { inner }))
    }

    /// Returns verified pack metadata for UI display.
    #[must_use]
    pub fn info(&self) -> PackInfoFfi {
        self.inner.info().clone().into()
    }

    /// Executes a synchronous TTL-aware multilingual FTS5 search.
    pub fn search(
        &self,
        query: String,
        today_utc: String,
        jurisdiction: Option<String>,
        language: Option<String>,
        limit: u32,
    ) -> Result<SearchResponseFfi, SirkafFfiError> {
        let outcome = self.inner.search(&OfflineSearchQuery {
            text: query,
            today_utc,
            jurisdiction,
            language,
            limit,
        })?;
        Ok(outcome.into())
    }

    /// Executes the deterministic Phase 4 guarded query router:
    /// pre-LLM emergency short-circuit -> FTS5 search -> freshness & BM25
    /// confidence gates -> optional opt-in HTTPS extractive summary -> fail-closed
    /// post-LLM `(value, unit)` + citation verification.
    #[allow(clippy::too_many_arguments)]
    pub fn query_guarded_rag(
        &self,
        query: String,
        today_utc: String,
        locale_hint: Option<String>,
        jurisdiction: Option<String>,
        language: Option<String>,
        limit: u32,
        rag_config: Option<RagRequestConfigFfi>,
    ) -> Result<GuardedQueryResponseFfi, SirkafFfiError> {
        let core_cfg: Option<sirkaf_core::RagRequestConfig> = rag_config.map(Into::into);
        let outcome = route_guarded_query(
            &self.inner,
            &OfflineSearchQuery {
                text: query,
                today_utc,
                jurisdiction,
                language,
                limit,
            },
            locale_hint.as_deref(),
            core_cfg.as_ref(),
        )?;
        Ok(outcome.into())
    }
}

/// Screens a query locally for acute emergency red flags before any search.
#[uniffi::export]
#[must_use]
pub fn screen_query_red_flags_ffi(query: String, locale_hint: Option<String>) -> RedFlagOutcomeFfi {
    screen_query_red_flags(&query, locale_hint.as_deref()).into()
}

/// Verifies a signed `.pack` + manifest and atomically installs it into
/// `dest_dir/active_filename`, enforcing monotonic `pack_version`.
#[uniffi::export]
pub fn import_verified_pack(
    pack_path: String,
    manifest_path: String,
    pubkey_hex: String,
    active_version: Option<u64>,
    dest_dir: String,
    active_filename: String,
) -> Result<PackInfoFfi, SirkafFfiError> {
    let info = import_verified_pack_files(
        Path::new(&pack_path),
        Path::new(&manifest_path),
        &pubkey_hex,
        active_version,
        Path::new(&dest_dir),
        &active_filename,
    )?;
    Ok(info.into())
}

/// Converts a clinical laboratory value deterministically between SI and
/// conventional units.
#[uniffi::export]
pub fn convert_lab_value(
    analyte: LabAnalyteFfi,
    value: f64,
    from: LabUnitFfi,
    to: LabUnitFfi,
) -> Result<LabResultFfi, SirkafFfiError> {
    let out = calc::convert_lab_value(analyte.into(), value, from.into(), to.into())?;
    Ok(LabResultFfi {
        value: out.value,
        from_unit: out.from_unit.into(),
        to_unit: out.to_unit.into(),
        sanity_notice: out.sanity_notice.into(),
        assay_calibration_dependent: out.assay_calibration_dependent,
    })
}

/// Returns compatible units for the selected analyte in UI display order.
#[uniffi::export]
#[must_use]
pub fn supported_units_for_analyte(analyte: LabAnalyteFfi) -> Vec<LabUnitFfi> {
    calc::supported_units_for_analyte(analyte.into())
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Computes syringe draw volume, dead-space consumption, optional active
/// hormone equivalent, and 10x decimal-error guard from user inputs.
#[uniffi::export]
pub fn compute_injection_volume(
    desired_dose_mg: f64,
    concentration_mg_per_ml: f64,
    dead_space_ml: f64,
    ester: Option<HormoneEsterFfi>,
) -> Result<VolumeResultFfi, SirkafFfiError> {
    let active_molecular_weight_ratio =
        ester.map(|e| calc::HormoneEster::from(e).active_mass_fraction());
    let out = calc::compute_injection_volume(&calc::VolumeCalcInput {
        desired_dose_mg,
        concentration_mg_per_ml,
        dead_space_ml,
        active_molecular_weight_ratio,
    })?;
    Ok(VolumeResultFfi {
        draw_volume_ml: out.draw_volume_ml,
        total_vial_consumption_ml: out.total_vial_consumption_ml,
        active_hormone_equivalent_mg: out.active_hormone_equivalent_mg,
        alert: out.alert.into(),
    })
}

/// Returns verified IUPAC 2021 ester molar-mass metadata for display.
#[uniffi::export]
#[must_use]
pub fn hormone_ester_info(ester: HormoneEsterFfi) -> HormoneEsterInfoFfi {
    let domain = calc::HormoneEster::from(ester);
    HormoneEsterInfoFfi {
        molar_mass_g_per_mol: domain.molar_mass_g_per_mol(),
        parent_molar_mass_g_per_mol: domain.parent_molar_mass_g_per_mol(),
        active_mass_fraction: domain.active_mass_fraction(),
        pubchem_cid: domain.pubchem_cid(),
    }
}

/// Returns representative hub dead-space volume in mL for a syringe preset.
#[uniffi::export]
#[must_use]
pub fn syringe_dead_space_ml(preset: SyringeDeadSpacePresetFfi) -> f64 {
    calc::SyringeDeadSpacePreset::from(preset).typical_dead_space_ml()
}

/// Evaluates an educational 3-compartment estradiol ester PK curve with
/// preset-specific variability bands and evidence-quality grading.
#[uniffi::export]
pub fn evaluate_estradiol_pk_preset(
    preset: EstradiolPresetFfi,
    dose_mg: f64,
    interval_days: f64,
    sample_times_days: Vec<f64>,
    steady_state: bool,
) -> Result<PkCurveFfi, SirkafFfiError> {
    let domain_preset = calc::EstradiolPkPreset::from(preset);
    let out = calc::evaluate_estradiol_preset_curve(
        domain_preset,
        &calc::PkScheduleQuery {
            dose_mg,
            interval_days,
            sample_times_days,
            steady_state,
        },
    )?;
    let (band_low, band_high) = domain_preset.variability_band();
    Ok(PkCurveFfi {
        points: out
            .points
            .into_iter()
            .map(|pt| PkPointFfi {
                time_days: pt.time_days,
                median_concentration: pt.median_concentration,
                low_band_concentration: pt.low_band_concentration,
                high_band_concentration: pt.high_band_concentration,
            })
            .collect(),
        cycle_mean_concentration: out.cycle_mean_concentration,
        evidence_quality: domain_preset.evidence_quality().into(),
        band_low_multiplier: band_low,
        band_high_multiplier: band_high,
    })
}

/// Evaluates an educational 3-compartment testosterone ester PK curve
/// (Phase 6B presets) with preset-specific variability bands and
/// evidence-quality grading. Concentrations are SI `nmol/L`; multiply by
/// `28.8431` for `ng/dL` display (IUPAC 2021 testosterone molar mass).
#[uniffi::export]
pub fn evaluate_testosterone_pk_preset(
    preset: TestosteronePresetFfi,
    dose_mg: f64,
    interval_days: f64,
    sample_times_days: Vec<f64>,
    steady_state: bool,
) -> Result<PkCurveFfi, SirkafFfiError> {
    let domain_preset = calc::TestosteronePkPreset::from(preset);
    let out = calc::evaluate_testosterone_preset_curve(
        domain_preset,
        &calc::PkScheduleQuery {
            dose_mg,
            interval_days,
            sample_times_days,
            steady_state,
        },
    )?;
    let (band_low, band_high) = domain_preset.variability_band();
    Ok(PkCurveFfi {
        points: out
            .points
            .into_iter()
            .map(|pt| PkPointFfi {
                time_days: pt.time_days,
                median_concentration: pt.median_concentration,
                low_band_concentration: pt.low_band_concentration,
                high_band_concentration: pt.high_band_concentration,
            })
            .collect(),
        cycle_mean_concentration: out.cycle_mean_concentration,
        evidence_quality: domain_preset.evidence_quality().into(),
        band_low_multiplier: band_low,
        band_high_multiplier: band_high,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_metadata_probes_match_core() {
        assert_eq!(sirkaf_kb_schema_version(), 1);
        assert_eq!(sirkaf_is_rag_https_compiled(), cfg!(feature = "rag-https"));
    }

    #[test]
    fn lab_conversion_ffi_matches_iupac_2021_and_rejects_negative() {
        let units = supported_units_for_analyte(LabAnalyteFfi::Estradiol);
        assert_eq!(units, vec![LabUnitFfi::PgPerMl, LabUnitFfi::PmolPerL]);
        let out = convert_lab_value(
            LabAnalyteFfi::Estradiol,
            100.0,
            LabUnitFfi::PgPerMl,
            LabUnitFfi::PmolPerL,
        )
        .unwrap();
        assert!((out.value - 100_000.0 / 272.388).abs() < 1e-10);
        assert_eq!(out.sanity_notice, SanityNoticeFfi::None);
        assert!(!out.assay_calibration_dependent);

        let extreme = convert_lab_value(
            LabAnalyteFfi::Estradiol,
            2_500.0,
            LabUnitFfi::PgPerMl,
            LabUnitFfi::PmolPerL,
        )
        .unwrap();
        assert_eq!(
            extreme.sanity_notice,
            SanityNoticeFfi::ExtremeValueCheckUnit
        );

        let err = convert_lab_value(
            LabAnalyteFfi::Estradiol,
            -1.0,
            LabUnitFfi::PgPerMl,
            LabUnitFfi::PmolPerL,
        )
        .unwrap_err();
        assert!(matches!(err, SirkafFfiError::InvalidInput { .. }));
    }

    #[test]
    fn volume_and_ester_ffi_match_approved_contracts() {
        let info = hormone_ester_info(HormoneEsterFfi::EstradiolValerate);
        assert!((info.active_mass_fraction - 0.764049).abs() < 1e-6);
        assert_eq!(info.pubchem_cid, 13_791);
        assert!((info.molar_mass_g_per_mol - 356.506).abs() < 1e-9);

        let dead = syringe_dead_space_ml(SyringeDeadSpacePresetFfi::LowDeadSpaceDetachable);
        assert!((dead - 0.025).abs() < 1e-12);

        let out =
            compute_injection_volume(4.0, 40.0, dead, Some(HormoneEsterFfi::EstradiolValerate))
                .unwrap();
        assert!((out.draw_volume_ml - 0.10).abs() < 1e-12);
        assert!((out.total_vial_consumption_ml - 0.125).abs() < 1e-12);
        assert!((out.active_hormone_equivalent_mg.unwrap() - 4.0 * 0.764049).abs() < 1e-4);
        assert_eq!(out.alert, TypoGuardAlertFfi::None);

        let typo = compute_injection_volume(40.0, 10.0, 0.025, None).unwrap();
        assert_eq!(typo.alert, TypoGuardAlertFfi::PossibleTenfoldDecimalError);

        let bad = compute_injection_volume(4.0, 0.0, 0.025, None).unwrap_err();
        assert!(matches!(bad, SirkafFfiError::InvalidInput { .. }));
    }

    #[test]
    fn pk_preset_ffi_returns_curves_and_quality_metadata() {
        let out = evaluate_estradiol_pk_preset(
            EstradiolPresetFfi::EvIm,
            4.0,
            7.0,
            vec![0.0, 0.5, 1.0, 3.5, 7.0],
            true,
        )
        .unwrap();
        assert_eq!(out.points.len(), 5);
        assert_eq!(out.evidence_quality, PkEvidenceQualityFfi::High);
        assert_eq!(out.band_low_multiplier, 0.60);
        assert_eq!(out.band_high_multiplier, 1.65);
        let expected_mean = (478.0 * 4.0) / (1.24 * 7.0);
        assert!((out.cycle_mean_concentration - expected_mean).abs() / expected_mean < 1e-12);
        for pt in &out.points {
            assert!(pt.median_concentration.is_finite() && pt.median_concentration >= 0.0);
            assert!(pt.low_band_concentration <= pt.median_concentration);
            assert!(pt.high_band_concentration >= pt.median_concentration);
        }

        let bad =
            evaluate_estradiol_pk_preset(EstradiolPresetFfi::EvIm, -1.0, 7.0, vec![0.0, 1.0], true)
                .unwrap_err();
        assert!(matches!(bad, SirkafFfiError::InvalidInput { .. }));
    }

    #[test]
    fn testosterone_pk_preset_ffi_returns_curves_and_quality_metadata() {
        let out = evaluate_testosterone_pk_preset(
            TestosteronePresetFfi::TeIm,
            250.0,
            21.0,
            vec![0.0, 1.0, 3.5, 7.0, 14.0, 21.0],
            true,
        )
        .unwrap();
        assert_eq!(out.points.len(), 6);
        assert_eq!(out.evidence_quality, PkEvidenceQualityFfi::High);
        assert_eq!(out.band_low_multiplier, 0.60);
        assert_eq!(out.band_high_multiplier, 1.65);
        // Cavg,ss at the standard 250 mg q21d regimen is ~19.66 nmol/L
        // (dossier section 4.3); AUC identity pins the analytic mean.
        let expected_mean = (0.254_436 * 250.0) / (0.154_033 * 21.0);
        assert!((out.cycle_mean_concentration - expected_mean).abs() / expected_mean < 1e-12);
        for pt in &out.points {
            assert!(pt.median_concentration.is_finite() && pt.median_concentration >= 0.0);
            assert!(pt.low_band_concentration <= pt.median_concentration);
            assert!(pt.high_band_concentration >= pt.median_concentration);
        }

        // TU preset carries the widest band (tea-seed/castor formulation spread).
        let tu = evaluate_testosterone_pk_preset(
            TestosteronePresetFfi::TuIm,
            1000.0,
            70.0,
            vec![0.0, 7.0, 35.0, 70.0],
            false,
        )
        .unwrap();
        assert_eq!(
            tu.evidence_quality,
            PkEvidenceQualityFfi::LowHighUncertainty
        );
        assert_eq!(tu.band_low_multiplier, 0.50);
        assert_eq!(tu.band_high_multiplier, 2.00);
        assert!((tu.cycle_mean_concentration * 28.8431) > 500.0); // ng/dL sanity

        let bad = evaluate_testosterone_pk_preset(
            TestosteronePresetFfi::TeIm,
            -1.0,
            21.0,
            vec![0.0, 1.0],
            true,
        )
        .unwrap_err();
        assert!(matches!(bad, SirkafFfiError::InvalidInput { .. }));
    }

    #[test]
    fn red_flag_ffi_screens_multilingual_emergencies() {
        assert!(matches!(
            screen_query_red_flags_ffi(
                "I have severe chest pain".to_owned(),
                Some("en".to_owned())
            ),
            RedFlagOutcomeFfi::Intercepted { .. }
        ));
        assert_eq!(
            screen_query_red_flags_ffi("TMK madde 40".to_owned(), Some("tr".to_owned())),
            RedFlagOutcomeFfi::Clear
        );
    }

    #[test]
    fn offline_ffi_maps_missing_pack_and_invalid_arguments_fail_closed() {
        let open_err = SirkafOfflineKb::open("/definitely/missing.pack".to_owned()).unwrap_err();
        assert!(matches!(open_err, SirkafFfiError::IoError { .. }));

        let import_err = import_verified_pack(
            "/definitely/missing.pack".to_owned(),
            "/definitely/missing.manifest.json".to_owned(),
            "11".repeat(32),
            None,
            "/tmp".to_owned(),
            "../escape.pack".to_owned(),
        )
        .unwrap_err();
        assert!(matches!(import_err, SirkafFfiError::InvalidInput { .. }));

        let bad_manifest = import_verified_pack(
            "/definitely/missing.pack".to_owned(),
            "/definitely/missing.manifest.json".to_owned(),
            "not-hex".to_owned(),
            None,
            "/tmp".to_owned(),
            "active.pack".to_owned(),
        )
        .unwrap_err();
        assert!(matches!(bad_manifest, SirkafFfiError::IoError { .. }));
    }
}
