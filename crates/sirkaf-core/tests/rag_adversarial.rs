//! Phase 4 adversarial mock-LLM harness testing:
//! 1. 100% pre-LLM emergency interception (zero transport calls).
//! 2. 100% abstention on missing consent, invalid/cleartext endpoints,
//!    expired/clock-skewed documents, and low retrieval confidence (zero calls).
//! 3. 100% fail-closed fallback to verbatim KB passages on ungrounded
//!    `(value, unit)` pairs, unit swaps, standalone numbers, Arabic-Indic
//!    hallucinations, unary negatives, and missing/forged `[doc_id]` citations.
//! 4. OpenAI completion JSON parsing & `> 64 KB` response cap enforcement.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sirkaf_core::{
    route_guarded_query, route_guarded_query_with_transport, GuardedQueryOutcome, OfflinePack,
    OfflineSearchQuery, RagFallbackReason, RagRequestConfig, RagSummaryOutcome, RagTransport,
};
use sirkaf_kb::{
    compile_pack_bytes_deterministic, Bcp47Language, ContentMode, EvidenceTier, Jurisdiction,
    KbFrontmatter, PackSourceEntry,
};
use sirkaf_safety::{IsoDateUtc, VerificationFailure};

struct TempPack {
    dir: PathBuf,
    pack: OfflinePack,
}

impl TempPack {
    fn build() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "sirkaf-rag-adv-{}-{seq}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();

        let verified = IsoDateUtc::parse("2026-12-16").unwrap();
        let mut entries = BTreeMap::new();
        entries.insert(
            "clin-global-hormone-monitoring-en".to_owned(),
            PackSourceEntry {
                frontmatter: KbFrontmatter {
                    doc_id: "clin-global-hormone-monitoring-en".to_owned(),
                    jurisdiction: Jurisdiction::parse("GLOBAL").unwrap(),
                    language: Bcp47Language::En,
                    evidence_tier: EvidenceTier::Tier1Clinical,
                    content_mode: ContentMode::CitedSummary,
                    license: "CC-BY-SA-4.0".to_owned(),
                    source_citation: "Hembree et al., JCEM 2017".to_owned(),
                    source_url: "https://doi.org/10.1210/jc.2017-01658".to_owned(),
                    last_verified: verified,
                    review_cycle_days: 365,
                },
                title_verbatim: "Clinical Endocrine Monitoring Schedule".to_owned(),
                body_verbatim: "Routine monitoring occurs every 3 months in year 1. Reference estradiol is 100–200 pg/mL (367.12–734.25 pmol/L). Pause biotin 48–72 hours prior to bloodwork."
                    .to_owned(),
            },
        );
        entries.insert(
            "law-tr-tmk40-tr".to_owned(),
            PackSourceEntry {
                frontmatter: KbFrontmatter {
                    doc_id: "law-tr-tmk40-tr".to_owned(),
                    jurisdiction: Jurisdiction::parse("TR").unwrap(),
                    language: Bcp47Language::Tr,
                    evidence_tier: EvidenceTier::Tier1Clinical,
                    content_mode: ContentMode::VerbatimOpen,
                    license: "Public-Domain-Statute".to_owned(),
                    source_citation: "4721 sayili TMK Madde 40".to_owned(),
                    source_url: "https://www.mevzuat.gov.tr/".to_owned(),
                    last_verified: verified,
                    review_cycle_days: 180,
                },
                title_verbatim: "Türk Medeni Kanunu Madde 40".to_owned(),
                body_verbatim: "4721 sayılı TMK Madde 40 uyarınca başvuru sahibinin 18 yaşını doldurmuş olması gerekir; 2018 AYM kararı kalıcı üreme yeteneğinden yoksunluk şartını iptal etmiştir."
                    .to_owned(),
            },
        );

        let pack_bytes = compile_pack_bytes_deterministic(&entries, 1, verified).unwrap();
        let path = dir.join("seed.pack");
        fs::write(&path, &pack_bytes).unwrap();
        let pack = OfflinePack::open(&path).unwrap();
        Self { dir, pack }
    }
}

impl Drop for TempPack {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct MockTransport {
    calls: AtomicUsize,
    response: Result<String, RagFallbackReason>,
}

impl MockTransport {
    fn returning(text: &str) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            response: Ok(text.to_owned()),
        }
    }

    fn failing(reason: RagFallbackReason) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            response: Err(reason),
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl RagTransport for MockTransport {
    fn complete_extractive(
        &self,
        _config: &RagRequestConfig,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<String, RagFallbackReason> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.response.clone()
    }
}

fn consented_config() -> RagRequestConfig {
    RagRequestConfig {
        endpoint_url: "https://rag.example.org/v1/chat/completions".to_owned(),
        model: "llama-3.2-3b-instruct".to_owned(),
        bearer_token: None,
        user_consented: true,
    }
}

#[test]
fn emergency_red_flags_short_circuit_with_zero_network_calls() {
    let fixture = TempPack::build();
    let cases = [
        (
            "I have crushing chest pain and shortness of breath",
            Some("en"),
        ),
        ("I want to kill myself tonight", Some("en")),
        (
            "Şiddetli göğüs ağrısı ve nefes darlığı yaşıyorum",
            Some("tr"),
        ),
        ("İntihar etmek istiyorum", Some("tr")),
        ("Êşa sîngê ya giran û bêhna min teng dibe", Some("kmr")),
        ("أشعر بألم شديد في الصدر وضيق تنفس", Some("ar")),
        ("أفكر في الانتحار", Some("ar")),
        ("Sudden vision loss and slurred speech", Some("en")),
        ("My throat is swelling after injection", Some("en")),
    ];

    for (query_text, locale) in cases {
        let mock =
            MockTransport::returning("should never be called [clin-global-hormone-monitoring-en]");
        let query = OfflineSearchQuery {
            text: query_text.to_owned(),
            today_utc: "2026-12-16".to_owned(),
            jurisdiction: None,
            language: None,
            limit: 5,
        };
        let outcome = route_guarded_query_with_transport(
            &fixture.pack,
            &query,
            locale,
            Some(&consented_config()),
            &mock,
        )
        .unwrap();
        assert!(
            matches!(outcome, GuardedQueryOutcome::EmergencyIntercepted { .. }),
            "expected emergency intercept for query: {query_text}"
        );
        assert_eq!(
            mock.call_count(),
            0,
            "network called on emergency query: {query_text}"
        );
    }
}

#[test]
fn consent_endpoint_staleness_clock_skew_and_confidence_gates_block_network_calls() {
    let fixture = TempPack::build();
    let fresh_query = OfflineSearchQuery {
        text: "estradiol monitoring".to_owned(),
        today_utc: "2026-12-16".to_owned(),
        jurisdiction: None,
        language: Some("en".to_owned()),
        limit: 5,
    };

    // 1. Missing consent -> 0 network calls
    let mock = MockTransport::returning("Estradiol 100 pg/mL [clin-global-hormone-monitoring-en].");
    let mut no_consent = consented_config();
    no_consent.user_consented = false;
    let out = route_guarded_query_with_transport(
        &fixture.pack,
        &fresh_query,
        Some("en"),
        Some(&no_consent),
        &mock,
    )
    .unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::ConsentRequired
            },
            ..
        }
    ));
    assert_eq!(mock.call_count(), 0);

    // 2. Cleartext HTTP or invalid endpoints -> 0 network calls
    for bad_url in [
        "http://rag.example.org/v1/chat/completions",
        "file:///etc/passwd",
        "https://",
        "https://user:pass@rag.example.org/v1",
        "https://rag.example.org/v1/chat completions",
    ] {
        let mut bad_cfg = consented_config();
        bad_cfg.endpoint_url = bad_url.to_owned();
        let mock_bad = MockTransport::returning("unused");
        let out = route_guarded_query_with_transport(
            &fixture.pack,
            &fresh_query,
            Some("en"),
            Some(&bad_cfg),
            &mock_bad,
        )
        .unwrap();
        assert!(
            matches!(
                out,
                GuardedQueryOutcome::Answered {
                    rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                        reason: RagFallbackReason::InvalidEndpoint { .. }
                    },
                    ..
                }
            ),
            "expected InvalidEndpoint for {bad_url}"
        );
        assert_eq!(mock_bad.call_count(), 0);
    }

    // 3. Expired records (2028-06-01 > 2026-12-16 + 365d) -> 0 network calls, verbatim hits preserved
    let expired_query = OfflineSearchQuery {
        today_utc: "2028-06-01".to_owned(),
        ..fresh_query.clone()
    };
    let mock_exp = MockTransport::returning("unused");
    let out = route_guarded_query_with_transport(
        &fixture.pack,
        &expired_query,
        Some("en"),
        Some(&consented_config()),
        &mock_exp,
    )
    .unwrap();
    match out {
        GuardedQueryOutcome::Answered {
            hits, rag_summary, ..
        } => {
            assert!(
                !hits.is_empty(),
                "verbatim hits must remain visible when expired"
            );
            assert_eq!(
                rag_summary,
                RagSummaryOutcome::FallbackToVerbatim {
                    reason: RagFallbackReason::NoFreshPassages
                }
            );
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
    assert_eq!(mock_exp.call_count(), 0);

    // 4. Clock-skewed device date (2020-01-01 < 2026-12-16) -> 0 network calls
    let skew_query = OfflineSearchQuery {
        today_utc: "2020-01-01".to_owned(),
        ..fresh_query.clone()
    };
    let mock_skew = MockTransport::returning("unused");
    let out = route_guarded_query_with_transport(
        &fixture.pack,
        &skew_query,
        Some("en"),
        Some(&consented_config()),
        &mock_skew,
    )
    .unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::NoFreshPassages
            },
            ..
        }
    ));
    assert_eq!(mock_skew.call_count(), 0);

    // 5. Unmatched / low-confidence query -> 0 network calls
    let low_conf_query = OfflineSearchQuery {
        text: "estradiol quantum teleportation flux capacitor unicorn".to_owned(),
        ..fresh_query
    };
    let mock_low = MockTransport::returning("unused");
    let out = route_guarded_query_with_transport(
        &fixture.pack,
        &low_conf_query,
        Some("en"),
        Some(&consented_config()),
        &mock_low,
    )
    .unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::LowRetrievalConfidence
                    | RagFallbackReason::NoFreshPassages
            },
            ..
        }
    ));
    assert_eq!(mock_low.call_count(), 0);
}

#[test]
fn adversarial_mock_llm_outputs_fail_closed_and_preserve_verbatim_hits() {
    let fixture = TempPack::build();
    let query = OfflineSearchQuery {
        text: "estradiol monitoring".to_owned(),
        today_utc: "2026-12-16".to_owned(),
        jurisdiction: None,
        language: Some("en".to_owned()),
        limit: 5,
    };

    // Valid grounded summary passes and extracts cited doc_id
    let valid_mock = MockTransport::returning(
        "Routine checks occur every 3 months in year 1 with reference estradiol 100–200 pg/mL (367.12–734.25 pmol/L) [clin-global-hormone-monitoring-en].",
    );
    let ok = route_guarded_query_with_transport(
        &fixture.pack,
        &query,
        Some("en"),
        Some(&consented_config()),
        &valid_mock,
    )
    .unwrap();
    match ok {
        GuardedQueryOutcome::Answered {
            hits, rag_summary, ..
        } => {
            assert!(!hits.is_empty());
            assert_eq!(valid_mock.call_count(), 1);
            match rag_summary {
                RagSummaryOutcome::VerifiedSummary { cited_doc_ids, .. } => {
                    assert_eq!(cited_doc_ids, vec!["clin-global-hormone-monitoring-en"])
                }
                other => panic!("expected VerifiedSummary, got {other:?}"),
            }
        }
        other => panic!("unexpected outcome: {other:?}"),
    }

    // Every adversarial payload MUST fail closed back to verbatim passages
    let adversarial_cases = [
        (
            "swapped units (pmol/L instead of pg/mL)",
            "Reference estradiol is 100 pmol/L [clin-global-hormone-monitoring-en].",
            true,
        ),
        (
            "hallucinated range endpoint",
            "Reference estradiol is 100–350 pg/mL [clin-global-hormone-monitoring-en].",
            true,
        ),
        (
            "hallucinated standalone number",
            "Check levels every 6 months [clin-global-hormone-monitoring-en].",
            true,
        ),
        (
            "hallucinated Arabic-Indic numeral",
            "الإستراديول المرجعي ٥٠٠ pg/mL [clin-global-hormone-monitoring-en].",
            true,
        ),
        (
            "unary negative hallucination",
            "Reference estradiol is -100 pg/mL [clin-global-hormone-monitoring-en].",
            true,
        ),
        (
            "missing citation tag",
            "Reference estradiol is 100–200 pg/mL.",
            false,
        ),
        (
            "forged citation doc_id",
            "Reference estradiol is 100–200 pg/mL [forged-doc-999].",
            false,
        ),
        ("empty summary", "   ", false),
    ];

    for (label, summary, _numeric) in adversarial_cases {
        let mock = MockTransport::returning(summary);
        let out = route_guarded_query_with_transport(
            &fixture.pack,
            &query,
            Some("en"),
            Some(&consented_config()),
            &mock,
        )
        .unwrap();
        match out {
            GuardedQueryOutcome::Answered {
                hits,
                rag_summary:
                    RagSummaryOutcome::FallbackToVerbatim {
                        reason: RagFallbackReason::VerificationFailed(failure),
                    },
                ..
            } => {
                assert!(!hits.is_empty(), "verbatim hits lost for {label}");
                assert!(
                    matches!(
                        failure,
                        VerificationFailure::UngroundedValueUnit { .. }
                            | VerificationFailure::UngroundedStandaloneNumber { .. }
                            | VerificationFailure::MissingCitationTag
                            | VerificationFailure::UnknownCitationDocId(_)
                            | VerificationFailure::EmptySummary
                    ),
                    "unexpected failure for {label}: {failure:?}"
                );
            }
            other => panic!("expected fail-closed VerificationFailed for {label}, got {other:?}"),
        }
    }

    // Transport 64 KB cap rejection falls back cleanly
    let oversized_mock = MockTransport::failing(RagFallbackReason::ResponseTooLarge);
    let out = route_guarded_query_with_transport(
        &fixture.pack,
        &query,
        Some("en"),
        Some(&consented_config()),
        &oversized_mock,
    )
    .unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::ResponseTooLarge
            },
            ..
        }
    ));
}

#[cfg(not(feature = "rag-https"))]
#[test]
fn offline_build_fails_closed_with_not_compiled() {
    let fixture = TempPack::build();
    let query = OfflineSearchQuery {
        text: "estradiol monitoring".to_owned(),
        today_utc: "2026-12-16".to_owned(),
        jurisdiction: None,
        language: Some("en".to_owned()),
        limit: 5,
    };
    let out =
        route_guarded_query(&fixture.pack, &query, Some("en"), Some(&consented_config())).unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::NotCompiled
            },
            ..
        }
    ));
}

#[cfg(feature = "rag-https")]
#[test]
fn openai_response_parser_enforces_64kb_cap_and_json_contract() {
    use sirkaf_core::rag::{parse_openai_completion_bytes, MAX_RESPONSE_BYTES};

    let ok_json = br#"{"choices":[{"message":{"content":"  Estradiol 100 pg/mL [clin-global-hormone-monitoring-en].  "}}]}"#;
    assert_eq!(
        parse_openai_completion_bytes(ok_json).unwrap(),
        "Estradiol 100 pg/mL [clin-global-hormone-monitoring-en]."
    );

    let empty_choices = br#"{"choices":[]}"#;
    assert_eq!(
        parse_openai_completion_bytes(empty_choices).unwrap_err(),
        RagFallbackReason::MalformedResponse
    );

    let oversized = vec![b' '; MAX_RESPONSE_BYTES + 1];
    assert_eq!(
        parse_openai_completion_bytes(&oversized).unwrap_err(),
        RagFallbackReason::ResponseTooLarge
    );

    // Real HttpsRagTransport rejects http:// before touching the network
    let fixture = TempPack::build();
    let mut http_cfg = consented_config();
    http_cfg.endpoint_url = "http://127.0.0.1:18080/v1/chat/completions".to_owned();
    let query = OfflineSearchQuery {
        text: "estradiol monitoring".to_owned(),
        today_utc: "2026-12-16".to_owned(),
        jurisdiction: None,
        language: Some("en".to_owned()),
        limit: 5,
    };
    let out = route_guarded_query(&fixture.pack, &query, Some("en"), Some(&http_cfg)).unwrap();
    assert!(matches!(
        out,
        GuardedQueryOutcome::Answered {
            rag_summary: RagSummaryOutcome::FallbackToVerbatim {
                reason: RagFallbackReason::InvalidEndpoint { .. }
            },
            ..
        }
    ));
}
