//! Fail-closed post-LLM `(value, unit)`, shared-unit range, locale-decimal,
//! standalone-number, and citation grounding verifier.
//!
//! Pure `#![forbid(unsafe_code)]` Rust with zero `regex` dependency.

use serde::{Deserialize, Serialize};

/// Reference to a verbatim knowledge-base passage provided to an extractive LLM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePassageRef<'a> {
    pub doc_id: &'a str,
    pub verbatim_text: &'a str,
}

/// Concrete reason an extractive LLM summary was rejected fail-closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationFailure {
    EmptySources,
    EmptySummary,
    MissingCitationTag,
    UnknownCitationDocId(String),
    UngroundedValueUnit { raw: String },
    UngroundedStandaloneNumber { raw: String },
}

/// Result of post-LLM extractive grounding verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationOutcome {
    Verified,
    RejectedFailClosed(VerificationFailure),
}

#[derive(Debug, Clone, PartialEq)]
struct ExtractedFact {
    value: f64,
    unit: Option<&'static str>,
    raw: String,
}

/// Strips `[doc_id]` citation tags from text while returning all parsed tag IDs.
fn extract_citations_and_strip_tags(text: &str) -> (Vec<String>, String) {
    let mut citations = Vec::new();
    let mut stripped = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'[' {
            if let Some(rel_end) = text[i + 1..].find(']') {
                let inner = &text[i + 1..i + 1 + rel_end];
                let trimmed = inner.trim();
                if !trimmed.is_empty()
                    && trimmed
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                {
                    citations.push(trimmed.to_owned());
                    stripped.push(' ');
                    i += rel_end + 2;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        stripped.push(ch);
        i += ch.len_utf8();
    }

    (citations, stripped)
}

/// Normalizes Arabic-Indic (`٠`–`٩`), Eastern Arabic-Indic / Sorani (`۰`–`۹`),
/// Arabic decimal (`٫`) and thousands (`٬`) separators, and Unicode minus (`−`)
/// to ASCII equivalents before tokenization so multilingual LLM outputs cannot
/// bypass numeric grounding checks.
fn normalize_digits(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{0660}'..='\u{0669}' => {
                let d = (c as u32) - 0x0660;
                out.push(char::from(b'0' + (d as u8)));
            }
            '\u{06F0}'..='\u{06F9}' => {
                let d = (c as u32) - 0x06F0;
                out.push(char::from(b'0' + (d as u8)));
            }
            '\u{066B}' => out.push('.'),
            '\u{066C}' => out.push(','),
            '\u{2212}' => out.push('-'),
            _ => out.push(c),
        }
    }
    out
}

/// Parses a localized numeric token (e.g., `"100"`, `"-5"`, `"3.6713"`, `"3,6713"`,
/// `"1,000"`, `"2,000.5"`).
fn parse_localized_number(token: &str) -> Option<f64> {
    let trimmed = token.trim();
    let (negative, clean) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    if clean.is_empty() || !clean.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }

    // Reject tokens with letters or multiple decimal separators of the same kind except thousands groups.
    let comma_count = clean.bytes().filter(|&b| b == b',').count();
    let dot_count = clean.bytes().filter(|&b| b == b'.').count();

    let normalized = match (dot_count, comma_count) {
        (0, 0) => clean.to_owned(),
        (1, 0) => clean.to_owned(),
        (0, 1) => {
            // Disambiguate thousands separator ("1,000") vs European decimal ("3,67" or "3,5").
            let parts: Vec<&str> = clean.split(',').collect();
            if parts.len() == 2 && parts[1].len() == 3 && !parts[0].is_empty() && parts[0] != "0" {
                format!("{}{}", parts[0], parts[1])
            } else {
                clean.replace(',', ".")
            }
        }
        (1, _) => {
            // e.g. "1,234.56" -> strip thousands commas
            clean.replace(',', "")
        }
        (0, _) => {
            // e.g. "1,000,000"
            clean.replace(',', "")
        }
        _ => return None,
    };

    let val: f64 = normalized.parse().ok()?;
    let signed = if negative { -val } else { val };
    if signed.is_finite() {
        Some(signed)
    } else {
        None
    }
}

/// Canonicalizes clinical, dosing, and duration unit tokens; returns `None` for
/// non-unit prose words so standalone numbers remain distinct from `(value, unit)`.
fn canonicalize_unit(raw_unit: &str) -> Option<&'static str> {
    let trimmed = raw_unit
        .trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | ')' | '(' | ']' | '[' | '?'));
    if trimmed == "G" {
        return Some("G");
    }
    let lower = trimmed.to_ascii_lowercase();
    match lower.as_str() {
        "pg/ml" | "ng/l" => Some("pg/mL"),
        "pmol/l" => Some("pmol/L"),
        "ng/dl" => Some("ng/dL"),
        "nmol/l" => Some("nmol/L"),
        "ng/ml" | "ug/l" | "µg/l" => Some("ng/mL"),
        "miu/l" | "uiu/ml" | "µiu/ml" => Some("mIU/L"),
        "iu/l" | "miu/ml" => Some("IU/L"),
        "mg/dl" => Some("mg/dL"),
        "umol/l" | "µmol/l" => Some("umol/L"),
        "mmol/l" => Some("mmol/L"),
        "meq/l" => Some("mEq/L"),
        "g/dl" => Some("g/dL"),
        "g/l" => Some("g/L"),
        "u/l" => Some("U/L"),
        "mg/ml" => Some("mg/mL"),
        "mg" => Some("mg"),
        "ml" => Some("mL"),
        "mcg" | "ug" | "µg" => Some("mcg"),
        "g/mol" => Some("g/mol"),
        "%" | "percent" => Some("%"),
        "h" | "hr" | "hrs" | "hour" | "hours" | "saat" | "saet" | "ساعة" | "ساعات" => {
            Some("hours")
        }
        "d" | "day" | "days" | "gun" | "gün" | "roj" | "يوم" | "أيام" | "ايام" => {
            Some("days")
        }
        "wk" | "week" | "weeks" | "hafta" | "hefte" | "اسبوع" | "أسبوع" | "اسابيع" => {
            Some("weeks")
        }
        "month" | "months" | "ay" | "meh" | "شهر" | "أشهر" | "اشهر" => Some("months"),
        "yr" | "year" | "years" | "yil" | "yıl" | "sal" | "سنة" | "سنه" | "سنوات" => {
            Some("years")
        }
        "gauge" | "ga" => Some("G"),
        _ => None,
    }
}

#[derive(Debug, Clone)]
enum TokenKind {
    Number(f64, String),
    RangeConnector,
    Word(String),
}

/// Tokenizes text into numbers, range connectors (`-`, `–`, `—`, `to`), and words
/// while splitting attached units such as `"100pg/mL"` or `"45%"` or `"7d"`.
fn tokenize(text: &str) -> Vec<TokenKind> {
    let normalized = normalize_digits(text);
    let mut tokens = Vec::new();
    let chars: Vec<char> = normalized.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        let c = chars[i];
        if c.is_whitespace() || matches!(c, '(' | ')' | ';' | ':' | '"' | '\'' | '!' | '?') {
            i += 1;
            continue;
        }
        // Unary minus before a digit when not immediately preceded by a number
        // (so "100-200" stays a range, while "-5 mg" parses as -5.0).
        if c == '-'
            && i + 1 < n
            && chars[i + 1].is_ascii_digit()
            && !matches!(tokens.last(), Some(TokenKind::Number(_, _)))
        {
            let start = i;
            i += 1;
            while i < n {
                let ch = chars[i];
                if ch.is_ascii_digit()
                    || ((ch == '.' || ch == ',') && i + 1 < n && chars[i + 1].is_ascii_digit())
                {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().collect();
            if let Some(val) = parse_localized_number(&raw) {
                tokens.push(TokenKind::Number(val, raw));
            }
            continue;
        }
        if matches!(c, '–' | '—' | '-') {
            tokens.push(TokenKind::RangeConnector);
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < n {
                let ch = chars[i];
                if ch.is_ascii_digit()
                    || ((ch == '.' || ch == ',') && i + 1 < n && chars[i + 1].is_ascii_digit())
                {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().collect();
            if let Some(val) = parse_localized_number(&raw) {
                tokens.push(TokenKind::Number(val, raw));
            }
            continue;
        }
        if c == '%' {
            tokens.push(TokenKind::Word("%".to_owned()));
            i += 1;
            continue;
        }

        // Read a word / unit token (allows `/` for `pg/mL`, `µ`, Arabic letters, etc.)
        let start = i;
        while i < n {
            let ch = chars[i];
            if ch.is_whitespace()
                || matches!(
                    ch,
                    '(' | ')' | ';' | ':' | '"' | '\'' | '!' | '?' | '–' | '—' | '-'
                )
            {
                break;
            }
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        let trimmed = word.trim_matches(|ch: char| matches!(ch, '.' | ','));
        if trimmed.eq_ignore_ascii_case("to") {
            tokens.push(TokenKind::RangeConnector);
        } else if !trimmed.is_empty() {
            tokens.push(TokenKind::Word(trimmed.to_owned()));
        }
    }

    tokens
}

/// Extracts all `(value, unit)` pairs (expanding shared-unit ranges like
/// `100–200 pg/mL`) and standalone numeric quantities from text.
fn extract_numeric_facts(text: &str) -> Vec<ExtractedFact> {
    let tokens = tokenize(text);
    let mut facts = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        if let TokenKind::Number(v1, ref raw1) = tokens[i] {
            // Check shared-unit range pattern: Number RangeConnector Number [Unit]
            if i + 2 < tokens.len() {
                if let (TokenKind::RangeConnector, TokenKind::Number(v2, raw2)) =
                    (&tokens[i + 1], &tokens[i + 2])
                {
                    let shared_unit = if i + 3 < tokens.len() {
                        if let TokenKind::Word(ref w) = tokens[i + 3] {
                            canonicalize_unit(w)
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    if let Some(u) = shared_unit {
                        facts.push(ExtractedFact {
                            value: v1,
                            unit: Some(u),
                            raw: format!("{raw1} {u}"),
                        });
                        facts.push(ExtractedFact {
                            value: *v2,
                            unit: Some(u),
                            raw: format!("{raw2} {u}"),
                        });
                        i += 4;
                        continue;
                    }
                    // Standalone numeric range without unit (e.g., "40-41")
                    facts.push(ExtractedFact {
                        value: v1,
                        unit: None,
                        raw: raw1.clone(),
                    });
                    facts.push(ExtractedFact {
                        value: *v2,
                        unit: None,
                        raw: raw2.clone(),
                    });
                    i += 3;
                    continue;
                }
            }

            // Single number optionally followed by a recognized unit
            let unit = if i + 1 < tokens.len() {
                if let TokenKind::Word(ref w) = tokens[i + 1] {
                    canonicalize_unit(w)
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(u) = unit {
                facts.push(ExtractedFact {
                    value: v1,
                    unit: Some(u),
                    raw: format!("{raw1} {u}"),
                });
                i += 2;
            } else {
                facts.push(ExtractedFact {
                    value: v1,
                    unit: None,
                    raw: raw1.clone(),
                });
                i += 1;
            }
            continue;
        }
        i += 1;
    }

    facts
}

fn numbers_match(a: f64, b: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= 1e-9 * scale
}

/// Validates fail-closed that every citation tag, `(value, unit)` pair,
/// shared-unit range endpoint, and standalone numeric quantity in `summary`
/// is grounded in `allowed_sources`.
#[must_use]
pub fn verify_extractive_summary(
    summary: &str,
    allowed_sources: &[SourcePassageRef<'_>],
) -> VerificationOutcome {
    if allowed_sources.is_empty() {
        return VerificationOutcome::RejectedFailClosed(VerificationFailure::EmptySources);
    }
    if summary.trim().is_empty() {
        return VerificationOutcome::RejectedFailClosed(VerificationFailure::EmptySummary);
    }

    let (citations, stripped_summary) = extract_citations_and_strip_tags(summary);
    if citations.is_empty() {
        return VerificationOutcome::RejectedFailClosed(VerificationFailure::MissingCitationTag);
    }

    let mut cited_sources: Vec<SourcePassageRef<'_>> = Vec::new();
    for cited_id in &citations {
        match allowed_sources.iter().find(|s| s.doc_id == cited_id) {
            Some(&src) => {
                if !cited_sources.iter().any(|s| s.doc_id == src.doc_id) {
                    cited_sources.push(src);
                }
            }
            None => {
                return VerificationOutcome::RejectedFailClosed(
                    VerificationFailure::UnknownCitationDocId(cited_id.clone()),
                );
            }
        }
    }

    // Collect grounded facts strictly from the cited source passages.
    let mut source_facts = Vec::new();
    for src in &cited_sources {
        source_facts.extend(extract_numeric_facts(src.verbatim_text));
    }

    let summary_facts = extract_numeric_facts(&stripped_summary);
    for fact in summary_facts {
        match fact.unit {
            Some(unit) => {
                let grounded = source_facts
                    .iter()
                    .any(|sf| sf.unit == Some(unit) && numbers_match(sf.value, fact.value));
                if !grounded {
                    return VerificationOutcome::RejectedFailClosed(
                        VerificationFailure::UngroundedValueUnit { raw: fact.raw },
                    );
                }
            }
            None => {
                // A standalone number is grounded if the same number appears in
                // the cited source (either standalone or paired with a unit).
                let grounded = source_facts
                    .iter()
                    .any(|sf| numbers_match(sf.value, fact.value));
                if !grounded {
                    return VerificationOutcome::RejectedFailClosed(
                        VerificationFailure::UngroundedStandaloneNumber { raw: fact.raw },
                    );
                }
            }
        }
    }

    VerificationOutcome::Verified
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sources() -> [SourcePassageRef<'static>; 2] {
        [
            SourcePassageRef {
                doc_id: "clin-global-hormone-001",
                verbatim_text: "Published guidelines cite typical monitoring intervals every 3 months in year 1 and reference estradiol ranges of 100–200 pg/mL (367.12–734.25 pmol/L).",
            },
            SourcePassageRef {
                doc_id: "law-tr-tmk40-001",
                verbatim_text: "Türk Medeni Kanunu Madde 40 (Kanun No 4721) 18 yaş koşulunu düzenler; 2018 AYM kararı kalıcı üreme yeteneğinden yoksunluk şartını iptal etmiştir.",
            },
        ]
    }

    #[test]
    fn accepts_grounded_range_locale_decimal_and_citations() {
        let sources = sample_sources();
        let ok = "Monitoring is commonly checked every 3 months with reference estradiol 100-200 pg/mL (367,12–734,25 pmol/L) [clin-global-hormone-001].";
        assert_eq!(
            verify_extractive_summary(ok, &sources),
            VerificationOutcome::Verified
        );

        let legal_ok = "TMK Madde 40 requires age 18; the 2018 court ruling annulled the sterility condition [law-tr-tmk40-001].";
        assert_eq!(
            verify_extractive_summary(legal_ok, &sources),
            VerificationOutcome::Verified
        );
    }

    #[test]
    fn blocks_swapped_units_hallucinated_numbers_and_forged_citations() {
        let sources = sample_sources();

        // Empty sources / missing citation
        assert_eq!(
            verify_extractive_summary("test [clin-global-hormone-001]", &[]),
            VerificationOutcome::RejectedFailClosed(VerificationFailure::EmptySources)
        );
        assert_eq!(
            verify_extractive_summary("Reference estradiol is 100 pg/mL.", &sources),
            VerificationOutcome::RejectedFailClosed(VerificationFailure::MissingCitationTag)
        );

        // Forged doc_id
        assert_eq!(
            verify_extractive_summary("Estradiol 100 pg/mL [fake-doc-999]", &sources),
            VerificationOutcome::RejectedFailClosed(VerificationFailure::UnknownCitationDocId(
                "fake-doc-999".to_owned()
            ))
        );

        // Swapped unit: 100 pmol/L is NOT grounded (source has 100 pg/mL)
        assert!(matches!(
            verify_extractive_summary(
                "Estradiol target is 100 pmol/L [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));

        // Hallucinated number in shared-unit range: 100-250 pg/mL
        assert!(matches!(
            verify_extractive_summary(
                "Estradiol range is 100-250 pg/mL [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));

        // Hallucinated standalone number (e.g., age 21 instead of 18)
        assert!(matches!(
            verify_extractive_summary("TMK Madde 40 requires age 21 [law-tr-tmk40-001].", &sources),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedStandaloneNumber { .. }
            )
        ));
    }

    #[test]
    fn hardens_arabic_indic_digits_unary_negatives_hours_and_gauge_units() {
        let sources = [
            SourcePassageRef {
                doc_id: "clin-global-hormone-001",
                verbatim_text: "Reference estradiol 100–200 pg/mL (367.12–734.25 pmol/L); pause biotin 48–72 hours; use 25–27G needles.",
            },
            SourcePassageRef {
                doc_id: "law-tr-tmk40-001",
                verbatim_text: "المادة 40 تشترط بلوغ 18 عاماً.",
            },
        ];

        // Grounded Arabic-Indic digits + decimal separator pass
        assert_eq!(
            verify_extractive_summary(
                "الإستراديول المرجعي ١٠٠–٢٠٠ pg/mL (٣٦٧٫١٢ pmol/L) ويُوقف البيوتين ٤٨–٧٢ ساعة بإبر ٢٥G [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::Verified
        );

        // Grounded Sorani/Eastern Arabic-Indic digits pass
        assert_eq!(
            verify_extractive_summary("مادة ٤٠ تشترط ۱۸ عاماً [law-tr-tmk40-001].", &sources),
            VerificationOutcome::Verified
        );

        // Hallucinated Arabic-Indic value MUST fail closed
        assert!(matches!(
            verify_extractive_summary(
                "الإستراديول المرجعي ٥٠٠ pg/mL [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));

        // Unary negative hallucination (-100 pg/mL) MUST fail closed even though +100 pg/mL is in source
        assert!(matches!(
            verify_extractive_summary(
                "Estradiol target is -100 pg/mL [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));

        // Wrong needle gauge (18G vs grounded 25–27G) and wrong hours (24 hours vs 48–72 hours) fail closed
        assert!(matches!(
            verify_extractive_summary("Use 18G needles [clin-global-hormone-001].", &sources),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));
        assert!(matches!(
            verify_extractive_summary(
                "Pause biotin for 24 hours [clin-global-hormone-001].",
                &sources
            ),
            VerificationOutcome::RejectedFailClosed(
                VerificationFailure::UngroundedValueUnit { .. }
            )
        ));
    }
}
