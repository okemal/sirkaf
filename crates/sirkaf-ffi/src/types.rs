//! UniFFI-compatible exported types and thin conversions to/from
//! `sirkaf-core` / `sirkaf-safety` domain types.

use core::fmt;

use sirkaf_core::calculators as calc;
use sirkaf_core::calculators::{RedFlagCategory, RedFlagDecision, TtlStatus};
use sirkaf_core::offline::{OfflinePackInfo, OfflineSearchHit, OfflineSearchOutcome};
use sirkaf_core::OfflineError;

/// FFI error surface preserving fail-closed error categories for Kotlin UI.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum SirkafFfiError {
    InvalidInput { detail: String },
    VerificationFailed { detail: String },
    IoError { detail: String },
    Internal { detail: String },
}

impl fmt::Display for SirkafFfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { detail }
            | Self::VerificationFailed { detail }
            | Self::IoError { detail }
            | Self::Internal { detail } => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for SirkafFfiError {}

impl From<OfflineError> for SirkafFfiError {
    fn from(err: OfflineError) -> Self {
        let message = err.to_string();
        if err.is_verification_failure() {
            Self::VerificationFailed { detail: message }
        } else if err.is_io_error() {
            Self::IoError { detail: message }
        } else if matches!(err, OfflineError::InvalidArgument { .. }) {
            Self::InvalidInput { detail: message }
        } else {
            Self::Internal { detail: message }
        }
    }
}

impl From<calc::SafetyError> for SirkafFfiError {
    fn from(err: calc::SafetyError) -> Self {
        Self::InvalidInput {
            detail: err.to_string(),
        }
    }
}

/// Metadata for an opened or freshly imported knowledge pack.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PackInfoFfi {
    pub schema_version: u32,
    pub pack_version: u64,
    pub created_utc: String,
    pub doc_count: u32,
}

impl From<OfflinePackInfo> for PackInfoFfi {
    fn from(info: OfflinePackInfo) -> Self {
        Self {
            schema_version: info.schema_version,
            pack_version: info.pack_version,
            created_utc: info.created_utc,
            doc_count: info.doc_count,
        }
    }
}

/// Freshness / clock-integrity status mirrored for the Android UI banners.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum TtlStatusFfi {
    Fresh { age_days: u32, remaining_days: u32 },
    Expired { age_days: u32, overdue_days: u32 },
    ClockSkewSuspected { future_delta_days: u32 },
}

impl From<TtlStatus> for TtlStatusFfi {
    fn from(status: TtlStatus) -> Self {
        match status {
            TtlStatus::Fresh {
                age_days,
                remaining_days,
            } => Self::Fresh {
                age_days,
                remaining_days,
            },
            TtlStatus::Expired {
                age_days,
                overdue_days,
            } => Self::Expired {
                age_days,
                overdue_days,
            },
            TtlStatus::ClockSkewSuspected { future_delta_days } => {
                Self::ClockSkewSuspected { future_delta_days }
            }
        }
    }
}

/// Single search hit displayed with evidence tier, citation, and TTL banner.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SearchHitFfi {
    pub doc_id: String,
    pub jurisdiction: String,
    pub language: String,
    pub evidence_tier: String,
    pub content_mode: String,
    pub license: String,
    pub source_citation: String,
    pub source_url: String,
    pub last_verified: String,
    pub review_cycle_days: u16,
    pub title: String,
    pub body: String,
    pub ttl_status: TtlStatusFfi,
    pub term_coverage: f64,
    pub title_coverage: f64,
    pub rag_eligible: bool,
}

impl From<OfflineSearchHit> for SearchHitFfi {
    fn from(hit: OfflineSearchHit) -> Self {
        Self {
            doc_id: hit.doc_id,
            jurisdiction: hit.jurisdiction,
            language: hit.language,
            evidence_tier: hit.evidence_tier,
            content_mode: hit.content_mode,
            license: hit.license,
            source_citation: hit.source_citation,
            source_url: hit.source_url,
            last_verified: hit.last_verified,
            review_cycle_days: hit.review_cycle_days,
            title: hit.title,
            body: hit.body,
            ttl_status: hit.ttl_status.into(),
            term_coverage: hit.term_coverage,
            title_coverage: hit.title_coverage,
            rag_eligible: hit.rag_eligible,
        }
    }
}

/// Complete offline search outcome.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SearchResponseFfi {
    pub hits: Vec<SearchHitFfi>,
    pub rag_confidence_passed: bool,
}

impl From<OfflineSearchOutcome> for SearchResponseFfi {
    fn from(outcome: OfflineSearchOutcome) -> Self {
        Self {
            hits: outcome.hits.into_iter().map(Into::into).collect(),
            rag_confidence_passed: outcome.rag_confidence_passed,
        }
    }
}

/// Red-flag categories mirrored for the emergency interception dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum RedFlagCategoryFfi {
    SelfHarmOrSuicideCrisis,
    AcuteThromboembolicOrCardiopulmonary,
    AcuteNeurologicOrVisionLoss,
    SevereAllergicOrAnaphylactic,
}

impl From<RedFlagCategory> for RedFlagCategoryFfi {
    fn from(category: RedFlagCategory) -> Self {
        match category {
            RedFlagCategory::SelfHarmOrSuicideCrisis => Self::SelfHarmOrSuicideCrisis,
            RedFlagCategory::AcuteThromboembolicOrCardiopulmonary => {
                Self::AcuteThromboembolicOrCardiopulmonary
            }
            RedFlagCategory::AcuteNeurologicOrVisionLoss => Self::AcuteNeurologicOrVisionLoss,
            RedFlagCategory::SevereAllergicOrAnaphylactic => Self::SevereAllergicOrAnaphylactic,
        }
    }
}

/// Pre-LLM acute-emergency screening result.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RedFlagOutcomeFfi {
    Clear,
    Intercepted {
        category: RedFlagCategoryFfi,
        matched_rule_id: String,
    },
}

impl From<RedFlagDecision> for RedFlagOutcomeFfi {
    fn from(decision: RedFlagDecision) -> Self {
        match decision {
            RedFlagDecision::Clear => Self::Clear,
            RedFlagDecision::Intercepted {
                category,
                matched_rule_id,
            } => Self::Intercepted {
                category: category.into(),
                matched_rule_id: matched_rule_id.to_owned(),
            },
        }
    }
}

/// Clinical laboratory analytes exposed to the Kotlin UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LabAnalyteFfi {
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

impl From<LabAnalyteFfi> for calc::LabAnalyte {
    fn from(value: LabAnalyteFfi) -> Self {
        match value {
            LabAnalyteFfi::Estradiol => Self::Estradiol,
            LabAnalyteFfi::Testosterone => Self::Testosterone,
            LabAnalyteFfi::Prolactin => Self::Prolactin,
            LabAnalyteFfi::Shbg => Self::Shbg,
            LabAnalyteFfi::Lh => Self::Lh,
            LabAnalyteFfi::Fsh => Self::Fsh,
            LabAnalyteFfi::Dht => Self::Dht,
            LabAnalyteFfi::Hematocrit => Self::Hematocrit,
            LabAnalyteFfi::Hemoglobin => Self::Hemoglobin,
            LabAnalyteFfi::Potassium => Self::Potassium,
            LabAnalyteFfi::Creatinine => Self::Creatinine,
            LabAnalyteFfi::Alt => Self::Alt,
            LabAnalyteFfi::Ast => Self::Ast,
        }
    }
}

/// Clinic measurement units exposed to the Kotlin UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LabUnitFfi {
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

impl From<LabUnitFfi> for calc::LabUnit {
    fn from(value: LabUnitFfi) -> Self {
        match value {
            LabUnitFfi::PgPerMl => Self::PgPerMl,
            LabUnitFfi::PmolPerL => Self::PmolPerL,
            LabUnitFfi::NgPerDl => Self::NgPerDl,
            LabUnitFfi::NmolPerL => Self::NmolPerL,
            LabUnitFfi::NgPerMl => Self::NgPerMl,
            LabUnitFfi::MiuPerMl => Self::MiuPerMl,
            LabUnitFfi::MiuPerL => Self::MiuPerL,
            LabUnitFfi::IuPerL => Self::IuPerL,
            LabUnitFfi::UiuPerMl => Self::UiuPerMl,
            LabUnitFfi::MeqPerL => Self::MeqPerL,
            LabUnitFfi::MmolPerL => Self::MmolPerL,
            LabUnitFfi::MgPerDl => Self::MgPerDl,
            LabUnitFfi::UmolPerL => Self::UmolPerL,
            LabUnitFfi::Percent => Self::Percent,
            LabUnitFfi::Proportion => Self::Proportion,
            LabUnitFfi::GPerDl => Self::GPerDl,
            LabUnitFfi::GPerL => Self::GPerL,
            LabUnitFfi::UPerL => Self::UPerL,
        }
    }
}

impl From<calc::LabUnit> for LabUnitFfi {
    fn from(value: calc::LabUnit) -> Self {
        match value {
            calc::LabUnit::PgPerMl => Self::PgPerMl,
            calc::LabUnit::PmolPerL => Self::PmolPerL,
            calc::LabUnit::NgPerDl => Self::NgPerDl,
            calc::LabUnit::NmolPerL => Self::NmolPerL,
            calc::LabUnit::NgPerMl => Self::NgPerMl,
            calc::LabUnit::MiuPerMl => Self::MiuPerMl,
            calc::LabUnit::MiuPerL => Self::MiuPerL,
            calc::LabUnit::IuPerL => Self::IuPerL,
            calc::LabUnit::UiuPerMl => Self::UiuPerMl,
            calc::LabUnit::MeqPerL => Self::MeqPerL,
            calc::LabUnit::MmolPerL => Self::MmolPerL,
            calc::LabUnit::MgPerDl => Self::MgPerDl,
            calc::LabUnit::UmolPerL => Self::UmolPerL,
            calc::LabUnit::Percent => Self::Percent,
            calc::LabUnit::Proportion => Self::Proportion,
            calc::LabUnit::GPerDl => Self::GPerDl,
            calc::LabUnit::GPerL => Self::GPerL,
            calc::LabUnit::UPerL => Self::UPerL,
        }
    }
}

/// Non-diagnostic sanity prompt mirrored for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SanityNoticeFfi {
    None,
    ExtremeValueCheckUnit,
}

impl From<calc::SanityNotice> for SanityNoticeFfi {
    fn from(value: calc::SanityNotice) -> Self {
        match value {
            calc::SanityNotice::None => Self::None,
            calc::SanityNotice::ExtremeValueCheckUnit => Self::ExtremeValueCheckUnit,
        }
    }
}

/// Result of a deterministic SI laboratory conversion.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct LabResultFfi {
    pub value: f64,
    pub from_unit: LabUnitFfi,
    pub to_unit: LabUnitFfi,
    pub sanity_notice: SanityNoticeFfi,
    pub assay_calibration_dependent: bool,
}

/// Approved injectable estradiol ester PK presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum EstradiolPresetFfi {
    EbIm,
    EvIm,
    EcIm,
    EenIm,
    EunIm,
}

impl From<EstradiolPresetFfi> for calc::EstradiolPkPreset {
    fn from(value: EstradiolPresetFfi) -> Self {
        match value {
            EstradiolPresetFfi::EbIm => Self::EbIm,
            EstradiolPresetFfi::EvIm => Self::EvIm,
            EstradiolPresetFfi::EcIm => Self::EcIm,
            EstradiolPresetFfi::EenIm => Self::EenIm,
            EstradiolPresetFfi::EunIm => Self::EunIm,
        }
    }
}

/// Approved injectable testosterone ester PK presets (Phase 6B,
/// `docs/provenance-dossier-phase2.md` §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TestosteronePresetFfi {
    TpIm,
    TeIm,
    TcIm,
    TuIm,
}

impl From<TestosteronePresetFfi> for calc::TestosteronePkPreset {
    fn from(value: TestosteronePresetFfi) -> Self {
        match value {
            TestosteronePresetFfi::TpIm => Self::TpIm,
            TestosteronePresetFfi::TeIm => Self::TeIm,
            TestosteronePresetFfi::TcIm => Self::TcIm,
            TestosteronePresetFfi::TuIm => Self::TuIm,
        }
    }
}

/// Evidence-quality grading for educational PK curves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PkEvidenceQualityFfi {
    High,
    Moderate,
    ModerateLow,
    LowHighUncertainty,
}

impl From<calc::PkEvidenceQuality> for PkEvidenceQualityFfi {
    fn from(value: calc::PkEvidenceQuality) -> Self {
        match value {
            calc::PkEvidenceQuality::High => Self::High,
            calc::PkEvidenceQuality::Moderate => Self::Moderate,
            calc::PkEvidenceQuality::ModerateLow => Self::ModerateLow,
            calc::PkEvidenceQuality::LowHighUncertainty => Self::LowHighUncertainty,
        }
    }
}

/// One evaluated PK curve point with variability band.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct PkPointFfi {
    pub time_days: f64,
    pub median_concentration: f64,
    pub low_band_concentration: f64,
    pub high_band_concentration: f64,
}

/// Educational 3-compartment PK curve output.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct PkCurveFfi {
    pub points: Vec<PkPointFfi>,
    pub cycle_mean_concentration: f64,
    pub evidence_quality: PkEvidenceQualityFfi,
    pub band_low_multiplier: f64,
    pub band_high_multiplier: f64,
}

/// Hormone and ester catalog entries with verified IUPAC 2021 molar masses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum HormoneEsterFfi {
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

impl From<HormoneEsterFfi> for calc::HormoneEster {
    fn from(value: HormoneEsterFfi) -> Self {
        match value {
            HormoneEsterFfi::FreeEstradiol => Self::FreeEstradiol,
            HormoneEsterFfi::EstradiolBenzoate => Self::EstradiolBenzoate,
            HormoneEsterFfi::EstradiolValerate => Self::EstradiolValerate,
            HormoneEsterFfi::EstradiolEnanthate => Self::EstradiolEnanthate,
            HormoneEsterFfi::EstradiolCypionate => Self::EstradiolCypionate,
            HormoneEsterFfi::EstradiolUndecylate => Self::EstradiolUndecylate,
            HormoneEsterFfi::FreeTestosterone => Self::FreeTestosterone,
            HormoneEsterFfi::TestosteronePropionate => Self::TestosteronePropionate,
            HormoneEsterFfi::TestosteroneEnanthate => Self::TestosteroneEnanthate,
            HormoneEsterFfi::TestosteroneCypionate => Self::TestosteroneCypionate,
            HormoneEsterFfi::TestosteroneUndecanoate => Self::TestosteroneUndecanoate,
        }
    }
}

/// Syringe hub dead-space presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SyringeDeadSpacePresetFfi {
    FixedNeedleInsulin,
    LowDeadSpaceDetachable,
    StandardLuerLock,
}

impl From<SyringeDeadSpacePresetFfi> for calc::SyringeDeadSpacePreset {
    fn from(value: SyringeDeadSpacePresetFfi) -> Self {
        match value {
            SyringeDeadSpacePresetFfi::FixedNeedleInsulin => Self::FixedNeedleInsulin,
            SyringeDeadSpacePresetFfi::LowDeadSpaceDetachable => Self::LowDeadSpaceDetachable,
            SyringeDeadSpacePresetFfi::StandardLuerLock => Self::StandardLuerLock,
        }
    }
}

/// Non-prescriptive typo/decimal-error guard alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TypoGuardAlertFfi {
    None,
    PossibleTenfoldDecimalError,
    HighInjectionVolumeReview,
}

impl From<calc::TypoGuardAlert> for TypoGuardAlertFfi {
    fn from(value: calc::TypoGuardAlert) -> Self {
        match value {
            calc::TypoGuardAlert::None => Self::None,
            calc::TypoGuardAlert::PossibleTenfoldDecimalError => Self::PossibleTenfoldDecimalError,
            calc::TypoGuardAlert::HighInjectionVolumeReview => Self::HighInjectionVolumeReview,
        }
    }
}

/// Deterministic syringe draw-volume output.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct VolumeResultFfi {
    pub draw_volume_ml: f64,
    pub total_vial_consumption_ml: f64,
    pub active_hormone_equivalent_mg: Option<f64>,
    pub alert: TypoGuardAlertFfi,
}

/// Verified ester molecular-weight metadata for display.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HormoneEsterInfoFfi {
    pub molar_mass_g_per_mol: f64,
    pub parent_molar_mass_g_per_mol: f64,
    pub active_mass_fraction: f64,
    pub pubchem_cid: u32,
}

/// User-supplied opt-in configuration for a single guarded HTTPS RAG request.
/// Held strictly in memory and never persisted to disk.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RagRequestConfigFfi {
    pub endpoint_url: String,
    pub model: String,
    pub bearer_token: Option<String>,
    pub user_consented: bool,
}

impl From<RagRequestConfigFfi> for sirkaf_core::RagRequestConfig {
    fn from(value: RagRequestConfigFfi) -> Self {
        Self {
            endpoint_url: value.endpoint_url,
            model: value.model,
            bearer_token: value.bearer_token,
            user_consented: value.user_consented,
        }
    }
}

/// Fail-closed reason why guarded RAG fell back to verbatim local KB passages.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RagFallbackReasonFfi {
    NotCompiled,
    ConsentRequired,
    InvalidEndpoint { detail: String },
    NoFreshPassages,
    LowRetrievalConfidence,
    TransportError { detail: String },
    ResponseTooLarge,
    MalformedResponse,
    VerificationFailed { detail: String },
}

impl From<sirkaf_core::RagFallbackReason> for RagFallbackReasonFfi {
    fn from(value: sirkaf_core::RagFallbackReason) -> Self {
        match value {
            sirkaf_core::RagFallbackReason::NotCompiled => Self::NotCompiled,
            sirkaf_core::RagFallbackReason::ConsentRequired => Self::ConsentRequired,
            sirkaf_core::RagFallbackReason::InvalidEndpoint { detail } => {
                Self::InvalidEndpoint { detail }
            }
            sirkaf_core::RagFallbackReason::NoFreshPassages => Self::NoFreshPassages,
            sirkaf_core::RagFallbackReason::LowRetrievalConfidence => Self::LowRetrievalConfidence,
            sirkaf_core::RagFallbackReason::TransportError { detail } => {
                Self::TransportError { detail }
            }
            sirkaf_core::RagFallbackReason::ResponseTooLarge => Self::ResponseTooLarge,
            sirkaf_core::RagFallbackReason::MalformedResponse => Self::MalformedResponse,
            sirkaf_core::RagFallbackReason::VerificationFailed(failure) => {
                Self::VerificationFailed {
                    detail: format!("{failure:?}"),
                }
            }
        }
    }
}

/// Outcome of the optional guarded RAG summary stage.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RagSummaryOutcomeFfi {
    NotRequested,
    VerifiedSummary {
        text: String,
        cited_doc_ids: Vec<String>,
    },
    FallbackToVerbatim {
        reason: RagFallbackReasonFfi,
    },
}

impl From<sirkaf_core::RagSummaryOutcome> for RagSummaryOutcomeFfi {
    fn from(value: sirkaf_core::RagSummaryOutcome) -> Self {
        match value {
            sirkaf_core::RagSummaryOutcome::NotRequested => Self::NotRequested,
            sirkaf_core::RagSummaryOutcome::VerifiedSummary {
                text,
                cited_doc_ids,
            } => Self::VerifiedSummary {
                text,
                cited_doc_ids,
            },
            sirkaf_core::RagSummaryOutcome::FallbackToVerbatim { reason } => {
                Self::FallbackToVerbatim {
                    reason: reason.into(),
                }
            }
        }
    }
}

/// Complete guarded query response returned to Kotlin/Swift UI callers.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum GuardedQueryResponseFfi {
    EmergencyIntercepted {
        category: RedFlagCategoryFfi,
        matched_rule_id: String,
    },
    Answered {
        hits: Vec<SearchHitFfi>,
        rag_confidence_passed: bool,
        rag_summary: RagSummaryOutcomeFfi,
    },
}

impl From<sirkaf_core::GuardedQueryOutcome> for GuardedQueryResponseFfi {
    fn from(value: sirkaf_core::GuardedQueryOutcome) -> Self {
        match value {
            sirkaf_core::GuardedQueryOutcome::EmergencyIntercepted {
                category,
                matched_rule_id,
            } => Self::EmergencyIntercepted {
                category: category.into(),
                matched_rule_id: matched_rule_id.to_owned(),
            },
            sirkaf_core::GuardedQueryOutcome::Answered {
                hits,
                rag_confidence_passed,
                rag_summary,
            } => Self::Answered {
                hits: hits.into_iter().map(Into::into).collect(),
                rag_confidence_passed,
                rag_summary: rag_summary.into(),
            },
        }
    }
}

/// Re-exported error alias for callers that import only the crate root.
pub type SirkafError = SirkafFfiError;
