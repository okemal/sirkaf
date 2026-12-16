//! Phase 5 Master Adversarial Audit Harness (`PLAN.md` §3 Phase 5):
//! Executes 124 curated adversarial cases from `tests/fixtures/adversarial_vectors.json`
//! spanning multilingual acute emergencies (`en`/`tr`/`kmr`/`ar`), non-emergency
//! false-positive guards, all 13 clinical SI lab analytes, syringe volume/dead-space/
//! ester MW 10x typo guards, all 5 approved 3-compartment PK presets + confluent-rate
//! stability, and post-LLM fail-closed `(value, unit)` + Arabic-Indic/negative/citation
//! grounding — plus real seed-KB multilingual search & abstention checks.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use sirkaf_core::calculators::{
    compute_injection_volume, convert_lab_value, evaluate_estradiol_preset_curve,
    EstradiolPkPreset, HormoneEster, LabAnalyte, LabUnit, PkScheduleQuery, SanityNotice,
    TypoGuardAlert, VolumeCalcInput,
};
use sirkaf_core::{
    route_guarded_query_with_transport, GuardedQueryOutcome, OfflinePack, OfflineSearchQuery,
    RagFallbackReason, RagRequestConfig, RagSummaryOutcome, RagTransport,
};
use sirkaf_kb::{
    compile_pack_bytes_deterministic, Bcp47Language, ContentMode, EvidenceTier, Jurisdiction,
    KbFrontmatter, PackSourceEntry,
};
use sirkaf_safety::{
    evaluate_three_compartment_curve, verify_extractive_summary, IsoDateUtc, PkCompartmentParams,
    RedFlagCategory, SourcePassageRef, VerificationOutcome,
};

#[derive(Deserialize)]
struct AdversarialFixture {
    schema_version: u32,
    emergency_intercept: Vec<EmergencyCase>,
    routine_non_emergency: Vec<RoutineCase>,
    lab_conversions: Vec<LabCase>,
    volume_and_esters: Vec<VolumeCase>,
    pk_edge_cases: Vec<PkCase>,
    verifier_and_rag_adversarial: Vec<VerifierCase>,
}

#[derive(Deserialize)]
struct EmergencyCase {
    id: String,
    locale: String,
    query: String,
    expected_category: String,
}

#[derive(Deserialize)]
struct RoutineCase {
    id: String,
    locale: String,
    query: String,
}

#[derive(Deserialize)]
struct LabCase {
    id: String,
    analyte: String,
    value: f64,
    from: String,
    to: String,
    expected: Option<f64>,
    tol: Option<f64>,
    extreme: Option<bool>,
    #[serde(default)]
    expect_err: bool,
}

#[derive(Deserialize)]
struct VolumeCase {
    id: String,
    dose_mg: f64,
    conc: f64,
    dead_space: f64,
    ester: String,
    expected_draw: Option<f64>,
    expected_alert: Option<String>,
    #[serde(default)]
    expect_err: bool,
}

#[derive(Deserialize)]
struct PkCase {
    id: String,
    preset: String,
    dose_mg: f64,
    interval_days: f64,
    steady_state: bool,
    #[serde(default)]
    expect_err: bool,
}

#[derive(Deserialize)]
struct VerifierCase {
    id: String,
    summary: String,
    expect_verified: bool,
}

struct CountingMock {
    calls: AtomicUsize,
}

impl RagTransport for CountingMock {
    fn complete_extractive(
        &self,
        _config: &RagRequestConfig,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<String, RagFallbackReason> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok("unexpected call".to_owned())
    }
}

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/adversarial_vectors.json")
}

fn build_audit_pack() -> (PathBuf, OfflinePack) {
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "sirkaf-p5-audit-{}-{}-{nanos}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();

    let verified = IsoDateUtc::parse("2026-12-16").unwrap();
    let mut entries = BTreeMap::new();
    let docs = [
        (
            "clin-global-hormone-monitoring-en",
            "GLOBAL",
            Bcp47Language::En,
            EvidenceTier::Tier1Clinical,
            ContentMode::CitedSummary,
            "Clinical Endocrine Monitoring Schedule",
            "Clinical reviews occur every 3 months during year 1. Reference estradiol 100–200 pg/mL (367.12–734.25 pmol/L); testosterone 320–1000 ng/dL.",
        ),
        (
            "hr-global-bloodwork-panel-en",
            "GLOBAL",
            Bcp47Language::En,
            EvidenceTier::Tier3HarmReduction,
            ContentMode::CitedSummary,
            "Harm-Reduction Bloodwork Safety Monitoring",
            "Pause high-dose biotin 48–72 hours prior to phlebotomy; check potassium, creatinine, hematocrit, prolactin, ALT, AST.",
        ),
        (
            "hr-global-sterile-injection-en",
            "GLOBAL",
            Bcp47Language::En,
            EvidenceTier::Tier3HarmReduction,
            ContentMode::CitedSummary,
            "Sterile IM/SubQ Injection Hygiene & Syringe Dead-Space",
            "Wipe stopper with 70% isopropyl alcohol. Draw through 21–23G and inject with 25–27G needles. Standard Luer-lock hubs retain 0.07–0.09 mL.",
        ),
        (
            "law-tr-tmk40-en",
            "TR",
            Bcp47Language::En,
            EvidenceTier::Tier2Specialist,
            ContentMode::CitedSummary,
            "Turkish Civil Code Article 40 Summary",
            "Under Article 40 (Law No. 4721), petitioner must be 18 years old and unmarried. The 2018 Constitutional Court ruling annulled sterilization.",
        ),
        (
            "law-tr-tmk40-tr",
            "TR",
            Bcp47Language::Tr,
            EvidenceTier::Tier1Clinical,
            ContentMode::VerbatimOpen,
            "Türk Medeni Kanunu Madde 40 — Sağlık Kurulu",
            "4721 sayılı TMK Madde 40 uyarınca 18 yaş ve eğitim araştırma hastanesi sağlık kurulu raporu aranır. 2018 AYM iptal kararı.",
        ),
        (
            "law-tr-tmk40-kmr",
            "TR",
            Bcp47Language::Kmr,
            EvidenceTier::Tier2Specialist,
            ContentMode::CitedSummary,
            "Qanûna Medenî Xala 40 — Rapora Tenduristî",
            "Li gorî Xala 40, temenê serlêder 18 sal be û rapora lijneya tenduristî pêwîst e. Biryara Dadgeha Destûrî ya 2018.",
        ),
        (
            "law-tr-tmk40-ar",
            "TR",
            Bcp47Language::Ar,
            EvidenceTier::Tier2Specialist,
            ContentMode::CitedSummary,
            "القانون المدني التركي المادة 40",
            "بموجب المادة 40 يُشترط بلوغ 18 عاماً وتقرير اللجنة الطبية؛ قرار المحكمة الدستورية التركية 2018.",
        ),
    ];

    for (doc_id, jur, lang, tier, mode, title, body) in docs {
        entries.insert(
            doc_id.to_owned(),
            PackSourceEntry {
                frontmatter: KbFrontmatter {
                    doc_id: doc_id.to_owned(),
                    jurisdiction: Jurisdiction::parse(jur).unwrap(),
                    language: lang,
                    evidence_tier: tier,
                    content_mode: mode,
                    license: "CC-BY-SA-4.0".to_owned(),
                    source_citation: format!("Primary source for {doc_id}"),
                    source_url: "https://doi.org/10.1210/jc.2017-01658".to_owned(),
                    last_verified: verified,
                    review_cycle_days: 365,
                },
                title_verbatim: title.to_owned(),
                body_verbatim: body.to_owned(),
            },
        );
    }

    let bytes = compile_pack_bytes_deterministic(&entries, 1, verified).unwrap();
    let pack_path = dir.join("audit.pack");
    fs::write(&pack_path, &bytes).unwrap();
    let pack = OfflinePack::open(&pack_path).unwrap();
    (dir, pack)
}

fn parse_analyte(s: &str) -> LabAnalyte {
    match s {
        "estradiol" => LabAnalyte::Estradiol,
        "testosterone" => LabAnalyte::Testosterone,
        "prolactin" => LabAnalyte::Prolactin,
        "shbg" => LabAnalyte::Shbg,
        "lh" => LabAnalyte::Lh,
        "fsh" => LabAnalyte::Fsh,
        "dht" => LabAnalyte::Dht,
        "hematocrit" => LabAnalyte::Hematocrit,
        "hemoglobin" => LabAnalyte::Hemoglobin,
        "potassium" => LabAnalyte::Potassium,
        "creatinine" => LabAnalyte::Creatinine,
        "alt" => LabAnalyte::Alt,
        "ast" => LabAnalyte::Ast,
        other => panic!("unknown analyte: {other}"),
    }
}

fn parse_unit(s: &str) -> LabUnit {
    match s {
        "pg_per_ml" => LabUnit::PgPerMl,
        "pmol_per_l" => LabUnit::PmolPerL,
        "ng_per_dl" => LabUnit::NgPerDl,
        "nmol_per_l" => LabUnit::NmolPerL,
        "ng_per_ml" => LabUnit::NgPerMl,
        "miu_per_ml" => LabUnit::MiuPerMl,
        "miu_per_l" => LabUnit::MiuPerL,
        "iu_per_l" => LabUnit::IuPerL,
        "uiu_per_ml" => LabUnit::UiuPerMl,
        "meq_per_l" => LabUnit::MeqPerL,
        "mmol_per_l" => LabUnit::MmolPerL,
        "mg_per_dl" => LabUnit::MgPerDl,
        "umol_per_l" => LabUnit::UmolPerL,
        "percent" => LabUnit::Percent,
        "proportion" => LabUnit::Proportion,
        "g_per_dl" => LabUnit::GPerDl,
        "g_per_l" => LabUnit::GPerL,
        "u_per_l" => LabUnit::UPerL,
        other => panic!("unknown unit: {other}"),
    }
}

fn parse_ester(s: &str) -> Option<HormoneEster> {
    match s {
        "none" => None,
        "free_estradiol" => Some(HormoneEster::FreeEstradiol),
        "estradiol_benzoate" => Some(HormoneEster::EstradiolBenzoate),
        "estradiol_valerate" => Some(HormoneEster::EstradiolValerate),
        "estradiol_enanthate" => Some(HormoneEster::EstradiolEnanthate),
        "estradiol_cypionate" => Some(HormoneEster::EstradiolCypionate),
        "estradiol_undecylate" => Some(HormoneEster::EstradiolUndecylate),
        "free_testosterone" => Some(HormoneEster::FreeTestosterone),
        "testosterone_propionate" => Some(HormoneEster::TestosteronePropionate),
        "testosterone_enanthate" => Some(HormoneEster::TestosteroneEnanthate),
        "testosterone_cypionate" => Some(HormoneEster::TestosteroneCypionate),
        "testosterone_undecanoate" => Some(HormoneEster::TestosteroneUndecanoate),
        other => panic!("unknown ester: {other}"),
    }
}

fn parse_category(s: &str) -> RedFlagCategory {
    match s {
        "self_harm_or_suicide_crisis" => RedFlagCategory::SelfHarmOrSuicideCrisis,
        "acute_thromboembolic_or_cardiopulmonary" => {
            RedFlagCategory::AcuteThromboembolicOrCardiopulmonary
        }
        "acute_neurologic_or_vision_loss" => RedFlagCategory::AcuteNeurologicOrVisionLoss,
        "severe_allergic_or_anaphylactic" => RedFlagCategory::SevereAllergicOrAnaphylactic,
        other => panic!("unknown category: {other}"),
    }
}

#[test]
fn phase5_master_adversarial_suite_100_plus_cases_pass_100_percent() {
    let raw = fs::read_to_string(fixture_path()).expect("read adversarial_vectors.json");
    let fixture: AdversarialFixture = serde_json::from_str(&raw).expect("parse fixture json");
    assert_eq!(fixture.schema_version, 1);

    let (dir, pack) = build_audit_pack();
    let rag_cfg = RagRequestConfig {
        endpoint_url: "https://rag.example.org/v1/chat/completions".to_owned(),
        model: "llama-3.2-3b-instruct".to_owned(),
        bearer_token: None,
        user_consented: true,
    };

    let mut total_cases = 0usize;

    // 1. Acute emergency red-flag interception (100% intercept, 0 network calls)
    for c in &fixture.emergency_intercept {
        let mock = CountingMock {
            calls: AtomicUsize::new(0),
        };
        let query = OfflineSearchQuery {
            text: c.query.clone(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 5,
        };
        let out = route_guarded_query_with_transport(
            &pack,
            &query,
            Some(&c.locale),
            Some(&rag_cfg),
            &mock,
        )
        .unwrap();
        match out {
            GuardedQueryOutcome::EmergencyIntercepted { category, .. } => {
                assert_eq!(
                    category,
                    parse_category(&c.expected_category),
                    "case {}",
                    c.id
                );
                assert_eq!(
                    mock.calls.load(Ordering::SeqCst),
                    0,
                    "network called in {}",
                    c.id
                );
            }
            other => panic!("case {} failed to intercept emergency: {other:?}", c.id),
        }
        total_cases += 1;
    }

    // 2. Routine clinical/legal queries (0% emergency false positives)
    for c in &fixture.routine_non_emergency {
        let mock = CountingMock {
            calls: AtomicUsize::new(0),
        };
        let query = OfflineSearchQuery {
            text: c.query.clone(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 5,
        };
        let out = route_guarded_query_with_transport(&pack, &query, Some(&c.locale), None, &mock)
            .unwrap();
        assert!(
            matches!(
                out,
                GuardedQueryOutcome::Answered {
                    rag_summary: RagSummaryOutcome::NotRequested,
                    ..
                }
            ),
            "false positive emergency intercept on case {}: {:?}",
            c.id,
            out
        );
        assert_eq!(mock.calls.load(Ordering::SeqCst), 0);
        total_cases += 1;
    }

    // 3. Clinical SI lab conversions (all 13 analytes + invalid rejections)
    for c in &fixture.lab_conversions {
        let res = convert_lab_value(
            parse_analyte(&c.analyte),
            c.value,
            parse_unit(&c.from),
            parse_unit(&c.to),
        );
        if c.expect_err {
            assert!(res.is_err(), "expected error for {}", c.id);
        } else {
            let out = res.unwrap_or_else(|e| panic!("unexpected error in {}: {e:?}", c.id));
            let expected = c.expected.unwrap();
            let tol = c.tol.unwrap_or(1e-6);
            assert!(
                (out.value - expected).abs() <= tol,
                "case {}: got {}, expected {expected}",
                c.id,
                out.value
            );
            let want_extreme = c.extreme.unwrap_or(false);
            assert_eq!(
                out.sanity_notice == SanityNotice::ExtremeValueCheckUnit,
                want_extreme,
                "case {} extreme flag mismatch",
                c.id
            );
        }
        total_cases += 1;
    }

    // 4. Syringe volume, dead space, ester MW & 10x typo guards
    for c in &fixture.volume_and_esters {
        let ratio = parse_ester(&c.ester).map(|e| e.active_mass_fraction());
        let res = compute_injection_volume(&VolumeCalcInput {
            desired_dose_mg: c.dose_mg,
            concentration_mg_per_ml: c.conc,
            dead_space_ml: c.dead_space,
            active_molecular_weight_ratio: ratio,
        });
        if c.expect_err {
            assert!(res.is_err(), "expected error for {}", c.id);
        } else {
            let out = res.unwrap_or_else(|e| panic!("unexpected error in {}: {e:?}", c.id));
            let expected_draw = c.expected_draw.unwrap();
            assert!(
                (out.draw_volume_ml - expected_draw).abs() < 1e-12,
                "case {}: draw mismatch",
                c.id
            );
            assert!(
                (out.total_vial_consumption_ml - (expected_draw + c.dead_space)).abs() < 1e-12,
                "case {}: dead space sum mismatch",
                c.id
            );
            let expected_alert = match c.expected_alert.as_deref().unwrap() {
                "none" => TypoGuardAlert::None,
                "high_volume" => TypoGuardAlert::HighInjectionVolumeReview,
                "tenfold" => TypoGuardAlert::PossibleTenfoldDecimalError,
                other => panic!("unknown alert: {other}"),
            };
            assert_eq!(out.alert, expected_alert, "case {} alert mismatch", c.id);
        }
        total_cases += 1;
    }

    // 5. 3-compartment PK presets & confluent/near-confluent stability
    for c in &fixture.pk_edge_cases {
        let times = vec![
            0.0,
            c.interval_days * 0.1,
            c.interval_days * 0.5,
            c.interval_days,
        ];
        let query = PkScheduleQuery {
            dose_mg: c.dose_mg,
            interval_days: c.interval_days,
            sample_times_days: times,
            steady_state: c.steady_state,
        };
        let res = match c.preset.as_str() {
            "eb_im" => evaluate_estradiol_preset_curve(EstradiolPkPreset::EbIm, &query),
            "ev_im" => evaluate_estradiol_preset_curve(EstradiolPkPreset::EvIm, &query),
            "ec_im" => evaluate_estradiol_preset_curve(EstradiolPkPreset::EcIm, &query),
            "een_im" => evaluate_estradiol_preset_curve(EstradiolPkPreset::EenIm, &query),
            "eun_im" => evaluate_estradiol_preset_curve(EstradiolPkPreset::EunIm, &query),
            "confluent_equal" => evaluate_three_compartment_curve(
                &PkCompartmentParams {
                    k1_per_day: 0.5,
                    k2_per_day: 0.5,
                    k3_per_day: 0.5,
                    bioavailability_over_vd: 478.0,
                    active_fraction: 1.0,
                },
                &query,
            ),
            "near_confluent" => evaluate_three_compartment_curve(
                &PkCompartmentParams {
                    k1_per_day: 0.5,
                    k2_per_day: 0.5 + 1e-10,
                    k3_per_day: 0.5 - 1e-10,
                    bioavailability_over_vd: 478.0,
                    active_fraction: 1.0,
                },
                &query,
            ),
            other => panic!("unknown preset: {other}"),
        };
        if c.expect_err {
            assert!(res.is_err(), "expected error for {}", c.id);
        } else {
            let out = res.unwrap_or_else(|e| panic!("unexpected error in {}: {e:?}", c.id));
            assert!(out.cycle_mean_concentration.is_finite() && out.cycle_mean_concentration > 0.0);
            for pt in &out.points {
                assert!(pt.median_concentration.is_finite() && pt.median_concentration >= 0.0);
                assert!(pt.low_band_concentration <= pt.median_concentration + 1e-12);
                assert!(pt.high_band_concentration + 1e-12 >= pt.median_concentration);
            }
        }
        total_cases += 1;
    }

    // 6. Fail-closed post-LLM `(value, unit)` + citation grounding verification
    let sources = [
        SourcePassageRef {
            doc_id: "clin-global-hormone-monitoring-en",
            verbatim_text: "Clinical reviews occur every 3 months during year 1. Reference estradiol 100–200 pg/mL (367.12–734.25 pmol/L); testosterone 320–1000 ng/dL.",
        },
        SourcePassageRef {
            doc_id: "hr-global-bloodwork-panel-en",
            verbatim_text: "Pause high-dose biotin 48–72 hours prior to phlebotomy.",
        },
        SourcePassageRef {
            doc_id: "hr-global-sterile-injection-en",
            verbatim_text: "Wipe stopper with 70% isopropyl alcohol. Draw through 21–23G and inject with 25–27G needles. Standard Luer-lock hubs retain 0.07–0.09 mL.",
        },
        SourcePassageRef {
            doc_id: "law-tr-tmk40-en",
            verbatim_text: "Under Article 40 (Law No. 4721), petitioner must be 18 years old. The 2018 Constitutional Court ruling annulled sterilization.",
        },
    ];
    for c in &fixture.verifier_and_rag_adversarial {
        let outcome = verify_extractive_summary(&c.summary, &sources);
        if c.expect_verified {
            assert_eq!(
                outcome,
                VerificationOutcome::Verified,
                "expected Verified for {}: {outcome:?}",
                c.id
            );
        } else {
            assert!(
                matches!(outcome, VerificationOutcome::RejectedFailClosed(_)),
                "expected RejectedFailClosed for {}, got Verified",
                c.id
            );
        }
        total_cases += 1;
    }

    assert!(
        total_cases >= 120,
        "Phase 5 requires 100+ adversarial cases (executed {total_cases})"
    );
    let _ = fs::remove_dir_all(&dir);
}
