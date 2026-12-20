use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sirkaf_core::calculators::{
    compute_injection_volume, convert_lab_value, evaluate_estradiol_preset_curve,
    supported_units_for_analyte, EstradiolPkPreset, HormoneEster, LabAnalyte, LabUnit,
    PkEvidenceQuality, PkScheduleQuery, SafetyError, SyringeDeadSpacePreset, TypoGuardAlert,
    VolumeCalcInput,
};
use sirkaf_core::{
    import_verified_pack_files, screen_query_red_flags, OfflineError, OfflinePack,
    OfflineSearchQuery, MAX_MANIFEST_IMPORT_BYTES, MAX_PACK_IMPORT_BYTES,
};
use sirkaf_kb::{
    compile_pack_bytes_deterministic, sign_pack_manifest_from_seed_hex, Bcp47Language, ContentMode,
    EvidenceTier, Jurisdiction, KbError, KbFrontmatter, PackSourceEntry,
};
use sirkaf_safety::{IsoDateUtc, RedFlagDecision, TtlStatus};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "sirkaf_core_{prefix}_{}_{}",
        std::process::id(),
        id
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn frontmatter(
    doc_id: &str,
    jurisdiction: &str,
    language: Bcp47Language,
    tier: EvidenceTier,
    mode: ContentMode,
    last_verified: &str,
) -> KbFrontmatter {
    KbFrontmatter {
        doc_id: doc_id.to_owned(),
        jurisdiction: Jurisdiction::parse(jurisdiction).unwrap(),
        language,
        evidence_tier: tier,
        content_mode: mode,
        license: "CC-BY-SA-4.0".to_owned(),
        source_citation: format!("Citation for {doc_id}"),
        source_url: "https://example.org/reference".to_owned(),
        last_verified: IsoDateUtc::parse(last_verified).unwrap(),
        review_cycle_days: 180,
    }
}

fn sample_entries() -> BTreeMap<String, PackSourceEntry> {
    let mut entries = BTreeMap::new();
    let docs = [
        (
            "law-tr-tmk40-tr",
            "TR",
            Bcp47Language::Tr,
            EvidenceTier::Tier1Clinical,
            ContentMode::VerbatimOpen,
            "2026-12-16",
            "Türk Medeni Kanunu Madde 40",
            "Işık ve sağlık koşulları ile mahkeme izni başvuru süreci.",
        ),
        (
            "law-tr-tmk40-kmr",
            "TR",
            Bcp47Language::Kmr,
            EvidenceTier::Tier2Specialist,
            ContentMode::CitedSummary,
            "2026-12-16",
            "Tenduristî û Qanûna Medenî Xala 40",
            "Rêbera tenduristî û mafên qanûnî li Tirkiyê.",
        ),
        (
            "law-tr-tmk40-ar",
            "TR",
            Bcp47Language::Ar,
            EvidenceTier::Tier2Specialist,
            ContentMode::CitedSummary,
            "2026-12-16",
            "الإجراءات القانونية والصحة المادة 40",
            "ملخص إجراءات الاعتراف القانوني بالنوع الاجتماعي والصحة.",
        ),
        (
            "hr-global-expired-001",
            "GLOBAL",
            Bcp47Language::En,
            EvidenceTier::Tier3HarmReduction,
            ContentMode::CitedSummary,
            "2020-01-01",
            "Legacy Potassium Check",
            "Outdated monitoring record for expiration testing.",
        ),
    ];

    for (doc_id, jur, lang, tier, mode, verified, title, body) in docs {
        entries.insert(
            doc_id.to_owned(),
            PackSourceEntry {
                frontmatter: frontmatter(doc_id, jur, lang, tier, mode, verified),
                title_verbatim: title.to_owned(),
                body_verbatim: body.to_owned(),
            },
        );
    }
    entries
}

struct SignedPackFiles {
    pack: PathBuf,
    manifest: PathBuf,
    pubkey_hex: String,
}

fn write_signed_pack(dir: &Path, version: u64, seed_hex: &str) -> SignedPackFiles {
    let entries = sample_entries();
    let created = IsoDateUtc::parse("2026-12-16").unwrap();
    let bytes = compile_pack_bytes_deterministic(&entries, version, created).unwrap();
    let (manifest, pubkey_hex) = sign_pack_manifest_from_seed_hex(
        seed_hex,
        &bytes,
        version,
        created,
        u32::try_from(entries.len()).unwrap(),
    )
    .unwrap();

    let tag = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pack = dir.join(format!("v{version}_{tag}.pack"));
    let manifest_path = dir.join(format!("v{version}_{tag}.manifest.json"));
    fs::write(&pack, &bytes).unwrap();
    fs::write(&manifest_path, manifest.to_json().unwrap()).unwrap();

    SignedPackFiles {
        pack,
        manifest: manifest_path,
        pubkey_hex,
    }
}

#[test]
fn import_and_search_round_trip_handles_ttl_filters_and_skew() {
    let dir = temp_dir("roundtrip");
    let seed = "11".repeat(32);
    let signed = write_signed_pack(&dir, 2, &seed);
    let kb_dir = dir.join("kb");

    let info = import_verified_pack_files(
        &signed.pack,
        &signed.manifest,
        &signed.pubkey_hex,
        None,
        &kb_dir,
        "active.pack",
    )
    .unwrap();
    assert_eq!(info.pack_version, 2);
    assert_eq!(info.schema_version, 1);
    assert_eq!(info.doc_count, 4);
    assert_eq!(info.created_utc, "2026-12-16");

    let pack = OfflinePack::open(&kb_dir.join("active.pack")).unwrap();
    assert_eq!(pack.info(), &info);

    // Turkish uppercase İ/I/ı folding with fresh TTL
    let tr_out = pack
        .search(&OfflineSearchQuery {
            text: "SAĞLIK IŞIK?".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 10,
        })
        .unwrap();
    assert_eq!(tr_out.hits.len(), 1);
    let hit = &tr_out.hits[0];
    assert_eq!(hit.doc_id, "law-tr-tmk40-tr");
    assert_eq!(hit.jurisdiction, "TR");
    assert_eq!(hit.language, "tr");
    assert_eq!(hit.evidence_tier, "tier_1_clinical");
    assert_eq!(hit.content_mode, "verbatim_open");
    assert_eq!(hit.source_citation, "Citation for law-tr-tmk40-tr");
    assert!(hit.source_url.starts_with("https://"));
    assert_eq!(hit.last_verified, "2026-12-16");
    assert_eq!(hit.review_cycle_days, 180);
    assert_eq!(
        hit.ttl_status,
        TtlStatus::Fresh {
            age_days: 0,
            remaining_days: 180
        }
    );
    assert!(hit.rag_eligible);
    assert!(tr_out.rag_confidence_passed);

    // Kurmanji cross-typing + language filter
    let kmr_out = pack
        .search(&OfflineSearchQuery {
            text: "tenduristı qanuna".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: Some("TR".to_owned()),
            language: Some("kmr".to_owned()),
            limit: 10,
        })
        .unwrap();
    assert_eq!(kmr_out.hits[0].doc_id, "law-tr-tmk40-kmr");
    assert_eq!(kmr_out.hits[0].evidence_tier, "tier_2_specialist");
    assert_eq!(kmr_out.hits[0].content_mode, "cited_summary");

    // Arabic harakat/alef-hamza normalization + language filter
    let ar_out = pack
        .search(&OfflineSearchQuery {
            text: "الصِّحَّةُ الاجراءات".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: Some("ar".to_owned()),
            limit: 10,
        })
        .unwrap();
    assert_eq!(ar_out.hits[0].doc_id, "law-tr-tmk40-ar");

    // Expired document remains viewable offline but is excluded from RAG
    let expired = pack
        .search(&OfflineSearchQuery {
            text: "Legacy Potassium".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: Some("GLOBAL".to_owned()),
            language: Some("en".to_owned()),
            limit: 10,
        })
        .unwrap();
    assert_eq!(expired.hits[0].doc_id, "hr-global-expired-001");
    assert!(matches!(
        expired.hits[0].ttl_status,
        TtlStatus::Expired { .. }
    ));
    assert!(!expired.hits[0].rag_eligible);
    assert!(!expired.rag_confidence_passed);

    // Battery-drained 1970 RTC: fails closed with clock-skew suspicion
    let skewed = pack
        .search(&OfflineSearchQuery {
            text: "sağlık".to_owned(),
            today_utc: "1970-01-01".to_owned(),
            jurisdiction: None,
            language: Some("tr".to_owned()),
            limit: 10,
        })
        .unwrap();
    assert_eq!(skewed.hits[0].doc_id, "law-tr-tmk40-tr");
    assert!(matches!(
        skewed.hits[0].ttl_status,
        TtlStatus::ClockSkewSuspected { .. }
    ));
    assert!(!skewed.hits[0].rag_eligible);
    assert!(!skewed.rag_confidence_passed);

    // No hits and zero limit are graceful
    let none = pack
        .search(&OfflineSearchQuery {
            text: "zzzzz".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 10,
        })
        .unwrap();
    assert!(none.hits.is_empty());
    assert!(!none.rag_confidence_passed);

    let zero_limit = pack
        .search(&OfflineSearchQuery {
            text: "sağlık".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 0,
        })
        .unwrap();
    assert!(zero_limit.hits.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn import_rejects_tampered_rollback_wrong_key_and_bad_filename() {
    let dir = temp_dir("tamper");
    let seed = "11".repeat(32);
    let signed_v2 = write_signed_pack(&dir, 2, &seed);
    let signed_v3 = write_signed_pack(&dir, 3, &seed);
    let wrong_seed = "22".repeat(32);
    let wrong_signed = write_signed_pack(&dir, 2, &wrong_seed);
    let kb_dir = dir.join("kb");

    // Missing files surface I/O errors
    assert!(matches!(
        import_verified_pack_files(
            &dir.join("missing.pack"),
            &signed_v2.manifest,
            &signed_v2.pubkey_hex,
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::Io(_)))
    ));

    // Invalid pubkey hex
    assert!(matches!(
        import_verified_pack_files(
            &signed_v2.pack,
            &signed_v2.manifest,
            "not-hex",
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::InvalidHexEncoding))
    ));

    // Wrong verifying key -> signature failure
    assert!(matches!(
        import_verified_pack_files(
            &signed_v2.pack,
            &signed_v2.manifest,
            &wrong_signed.pubkey_hex,
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::SignatureVerificationFailed))
    ));

    // Bit-flipped pack payload -> digest mismatch
    let mut tampered = fs::read(&signed_v2.pack).unwrap();
    tampered[100] ^= 0x01;
    let tampered_path = dir.join("tampered.pack");
    fs::write(&tampered_path, &tampered).unwrap();
    assert!(matches!(
        import_verified_pack_files(
            &tampered_path,
            &signed_v2.manifest,
            &signed_v2.pubkey_hex,
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::DigestMismatch))
    ));

    // Path traversal / empty active filename rejected before filesystem swap
    assert!(matches!(
        import_verified_pack_files(
            &signed_v2.pack,
            &signed_v2.manifest,
            &signed_v2.pubkey_hex,
            None,
            &kb_dir,
            "../escape.pack"
        ),
        Err(OfflineError::InvalidArgument {
            field: "active_filename",
            ..
        })
    ));
    assert!(matches!(
        import_verified_pack_files(
            &signed_v2.pack,
            &signed_v2.manifest,
            &signed_v2.pubkey_hex,
            None,
            &kb_dir,
            ""
        ),
        Err(OfflineError::InvalidArgument {
            field: "active_filename",
            ..
        })
    ));

    // Valid v2 install, then monotonic v3 install
    let info2 = import_verified_pack_files(
        &signed_v2.pack,
        &signed_v2.manifest,
        &signed_v2.pubkey_hex,
        None,
        &kb_dir,
        "active.pack",
    )
    .unwrap();
    assert_eq!(info2.pack_version, 2);

    let info3 = import_verified_pack_files(
        &signed_v3.pack,
        &signed_v3.manifest,
        &signed_v3.pubkey_hex,
        Some(2),
        &kb_dir,
        "active.pack",
    )
    .unwrap();
    assert_eq!(info3.pack_version, 3);

    // Rollback/equal version rejected against active v3
    assert!(matches!(
        import_verified_pack_files(
            &signed_v2.pack,
            &signed_v2.manifest,
            &signed_v2.pubkey_hex,
            Some(3),
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::RollbackRejected {
            candidate: 2,
            active: 3
        }))
    ));
    assert!(matches!(
        import_verified_pack_files(
            &signed_v3.pack,
            &signed_v3.manifest,
            &signed_v3.pubkey_hex,
            Some(3),
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::Kb(KbError::RollbackRejected {
            candidate: 3,
            active: 3
        }))
    ));

    // Active pack still opens with version 3
    let pack = OfflinePack::open(&kb_dir.join("active.pack")).unwrap();
    assert_eq!(pack.info().pack_version, 3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn import_rejects_oversized_candidates_before_reading_into_memory() {
    let dir = temp_dir("oversized");
    let seed = "11".repeat(32);
    let signed = write_signed_pack(&dir, 1, &seed);
    let kb_dir = dir.join("kb");

    // Oversized candidate `.pack` (sparse file, so no real 64 MB disk write)
    // must be rejected via metadata BEFORE the unbounded `fs::read`.
    let oversized_pack = dir.join("oversized.pack");
    fs::File::create(&oversized_pack)
        .unwrap()
        .set_len(MAX_PACK_IMPORT_BYTES + 1)
        .unwrap();
    assert!(matches!(
        import_verified_pack_files(
            &oversized_pack,
            &signed.manifest,
            &signed.pubkey_hex,
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::InvalidArgument {
            field: "pack_path",
            ..
        })
    ));

    // Oversized candidate manifest (sparse file) likewise fails fast after the
    // legitimate pack passes its size gate.
    let oversized_manifest = dir.join("oversized.manifest.json");
    fs::File::create(&oversized_manifest)
        .unwrap()
        .set_len(MAX_MANIFEST_IMPORT_BYTES + 1)
        .unwrap();
    assert!(matches!(
        import_verified_pack_files(
            &signed.pack,
            &oversized_manifest,
            &signed.pubkey_hex,
            None,
            &kb_dir,
            "active.pack"
        ),
        Err(OfflineError::InvalidArgument {
            field: "manifest_path",
            ..
        })
    ));

    // The guards must not disturb legitimate small imports.
    let info = import_verified_pack_files(
        &signed.pack,
        &signed.manifest,
        &signed.pubkey_hex,
        None,
        &kb_dir,
        "active.pack",
    )
    .unwrap();
    assert_eq!(info.pack_version, 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn offline_pack_rejects_invalid_queries_and_missing_pack() {
    let dir = temp_dir("invalid");
    assert!(matches!(
        OfflinePack::open(&dir.join("missing.pack")),
        Err(OfflineError::Kb(KbError::Io(_)))
    ));

    let seed = "11".repeat(32);
    let signed = write_signed_pack(&dir, 1, &seed);
    let kb_dir = dir.join("kb");
    import_verified_pack_files(
        &signed.pack,
        &signed.manifest,
        &signed.pubkey_hex,
        None,
        &kb_dir,
        "active.pack",
    )
    .unwrap();
    let pack = OfflinePack::open(&kb_dir.join("active.pack")).unwrap();

    let invalid_date = pack
        .search(&OfflineSearchQuery {
            text: "sağlık".to_owned(),
            today_utc: "2026/12/16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 10,
        })
        .unwrap_err();
    assert!(matches!(
        invalid_date,
        OfflineError::InvalidArgument {
            field: "today_utc",
            ..
        }
    ));

    let invalid_jurisdiction = pack
        .search(&OfflineSearchQuery {
            text: "sağlık".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: Some("tr".to_owned()),
            language: None,
            limit: 10,
        })
        .unwrap_err();
    assert!(matches!(
        invalid_jurisdiction,
        OfflineError::InvalidArgument {
            field: "jurisdiction",
            ..
        }
    ));

    let invalid_language = pack
        .search(&OfflineSearchQuery {
            text: "sağlık".to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: Some("de".to_owned()),
            limit: 10,
        })
        .unwrap_err();
    assert!(matches!(
        invalid_language,
        OfflineError::InvalidArgument {
            field: "language",
            ..
        }
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn calculator_facade_matches_approved_phase2_contracts() {
    // SI conversion and supported-unit picker metadata
    assert_eq!(
        supported_units_for_analyte(LabAnalyte::Estradiol),
        vec![LabUnit::PgPerMl, LabUnit::PmolPerL]
    );
    let e2 = convert_lab_value(
        LabAnalyte::Estradiol,
        100.0,
        LabUnit::PgPerMl,
        LabUnit::PmolPerL,
    )
    .unwrap();
    assert!((e2.value - 100_000.0 / 272.388).abs() < 1e-10);
    assert!(e2.sanity_notice == sirkaf_core::calculators::SanityNotice::None);
    assert_eq!(
        convert_lab_value(
            LabAnalyte::Estradiol,
            -1.0,
            LabUnit::PgPerMl,
            LabUnit::PmolPerL
        ),
        Err(SafetyError::NegativeInput)
    );

    // Ester active mass fraction + volume/dead-space/10x guard
    let ratio = HormoneEster::EstradiolValerate.active_mass_fraction();
    assert!((ratio - 0.764049).abs() < 1e-6);
    let vol = compute_injection_volume(&VolumeCalcInput {
        desired_dose_mg: 4.0,
        concentration_mg_per_ml: 40.0,
        dead_space_ml: SyringeDeadSpacePreset::LowDeadSpaceDetachable.typical_dead_space_ml(),
        active_molecular_weight_ratio: Some(ratio),
    })
    .unwrap();
    assert!((vol.draw_volume_ml - 0.10).abs() < 1e-12);
    assert!((vol.total_vial_consumption_ml - 0.125).abs() < 1e-12);
    assert_eq!(vol.alert, TypoGuardAlert::None);
    let typo = compute_injection_volume(&VolumeCalcInput {
        desired_dose_mg: 40.0,
        concentration_mg_per_ml: 10.0,
        dead_space_ml: 0.025,
        active_molecular_weight_ratio: None,
    })
    .unwrap();
    assert_eq!(typo.alert, TypoGuardAlert::PossibleTenfoldDecimalError);

    // Educational PK preset curve
    assert_eq!(
        EstradiolPkPreset::EvIm.evidence_quality(),
        PkEvidenceQuality::High
    );
    assert_eq!(EstradiolPkPreset::EvIm.variability_band(), (0.60, 1.65));
    let curve = evaluate_estradiol_preset_curve(
        EstradiolPkPreset::EvIm,
        &PkScheduleQuery {
            dose_mg: 4.0,
            interval_days: 7.0,
            sample_times_days: vec![0.0, 0.5, 1.0, 3.5, 7.0],
            steady_state: true,
        },
    )
    .unwrap();
    assert_eq!(curve.points.len(), 5);
    for pt in &curve.points {
        assert!(pt.median_concentration.is_finite() && pt.median_concentration >= 0.0);
        assert!(pt.low_band_concentration <= pt.median_concentration);
        assert!(pt.high_band_concentration >= pt.median_concentration);
    }
    let expected_mean = (478.0 * 4.0) / (1.24 * 7.0);
    assert!((curve.cycle_mean_concentration - expected_mean).abs() / expected_mean < 1e-12);

    // Pre-LLM red flags
    assert!(matches!(
        screen_query_red_flags("I have severe chest pain", Some("en")),
        RedFlagDecision::Intercepted { .. }
    ));
    assert_eq!(
        screen_query_red_flags("TMK madde 40", Some("tr")),
        RedFlagDecision::Clear
    );
}
