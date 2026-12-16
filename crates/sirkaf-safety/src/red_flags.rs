//! Deterministic pre-LLM acute emergency red-flag screening across English
//! (`en`), Turkish (`tr`), Kurmanji/Sorani Kurdish (`kmr`/`ckb`), and Arabic (`ar`).
//!
//! Runs locally with zero network I/O before any FTS5 retrieval or optional LLM
//! routing. Always paired in the Android UI with a persistent 1-tap Emergency &
//! Crisis button independent of search.

use serde::{Deserialize, Serialize};

/// Categories of acute medical or crisis red flags intercepted locally before
/// any search or optional LLM call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedFlagCategory {
    SelfHarmOrSuicideCrisis,
    AcuteThromboembolicOrCardiopulmonary,
    AcuteNeurologicOrVisionLoss,
    SevereAllergicOrAnaphylactic,
}

/// Deterministic decision returned by pre-LLM red-flag screening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedFlagDecision {
    /// No acute emergency pattern matched.
    Clear,
    /// Acute emergency pattern matched; short-circuit immediately to crisis UI.
    Intercepted {
        category: RedFlagCategory,
        matched_rule_id: &'static str,
    },
}

struct RedFlagRule {
    id: &'static str,
    category: RedFlagCategory,
    /// Normalized phrases (ASCII-folded Latin or diacritic-stripped Arabic).
    phrases: &'static [&'static str],
}

const RULES: &[RedFlagRule] = &[
    RedFlagRule {
        id: "rf-crisis-self-harm",
        category: RedFlagCategory::SelfHarmOrSuicideCrisis,
        phrases: &[
            // English
            "kill myself",
            "end my life",
            "want to die",
            "suicide",
            "suicidal",
            "self harm",
            "self-harm",
            "overdose on purpose",
            // Turkish (folded: İ/I/ı->i, ö->o, ü->u, ş->s, ğ->g, ç->c)
            "intihar",
            "kendimi oldur",
            "olmek istiyorum",
            "kendime zarar",
            "yasamak istemiyorum",
            // Kurmanji Kurdish (folded)
            "xwekustin",
            "xwem bikujim",
            "dixwazim bimirim",
            // Arabic (diacritic/alef/teh-marbuta folded)
            "انتحار",
            "اقتل نفسي",
            "انهاء حياتي",
            "اريد ان اموت",
            "ايذاء النفس",
        ],
    },
    RedFlagRule {
        id: "rf-acute-vte-cardiopulmonary",
        category: RedFlagCategory::AcuteThromboembolicOrCardiopulmonary,
        phrases: &[
            // English
            "chest pain",
            "crushing chest",
            "cant breathe",
            "can't breathe",
            "cannot breathe",
            "shortness of breath",
            "coughing up blood",
            "coughing blood",
            "swollen red calf",
            "calf swelling and pain",
            "deep vein thrombosis",
            "pulmonary embolism",
            // Turkish (folded)
            "gogus agrisi",
            "nefes darligi",
            "nefes alamiyorum",
            "kan tukuru",
            "baldir sismesi",
            "bacakta ani sislik",
            "akciger embolisi",
            "derin ven trombozu",
            // Kurmanji (folded)
            "esa singe",
            "bina min tengine",
            "xwin veris",
            // Arabic (folded)
            "الم في الصدر",
            "الم الصدر",
            "ضيق تنفس",
            "لا استطيع التنفس",
            "سعال دم",
            "جلطه رئويه",
            "جلطه في الساق",
        ],
    },
    RedFlagRule {
        id: "rf-acute-neurologic-vision",
        category: RedFlagCategory::AcuteNeurologicOrVisionLoss,
        phrases: &[
            // English
            "sudden vision loss",
            "lost vision",
            "blind in one eye",
            "slurred speech",
            "facial droop",
            "face drooping",
            "weakness on one side",
            "worst headache of my life",
            "thunderclap headache",
            "having a stroke",
            // Turkish (folded)
            "ani gorme kaybi",
            "konusma bozuklugu",
            "yuzde kayma",
            "tek tarafli uyusma",
            "inme gecir",
            "felc gecir",
            // Kurmanji (folded)
            "windabuna ditine",
            "felc",
            // Arabic (folded)
            "فقدان البصر المفاجئ",
            "ثقل اللسان",
            "سكته دماغيه",
            "تنميل في نصف الوجه",
        ],
    },
    RedFlagRule {
        id: "rf-acute-anaphylaxis",
        category: RedFlagCategory::SevereAllergicOrAnaphylactic,
        phrases: &[
            // English
            "anaphylaxis",
            "throat swelling",
            "throat is swelling",
            "throat closing",
            "throat is closing",
            "tongue swelling",
            "tongue is swelling",
            "lips swelling",
            "lips are swelling",
            "severe allergic reaction",
            // Turkish (folded)
            "anafilaksi",
            "bogazim sisiyor",
            "dilim sisiyor",
            "siddetli alerjik reaksiyon",
            // Kurmanji (folded)
            "werimandina qirike",
            "anafilaksi",
            // Arabic (folded)
            "تورم الحلق",
            "تورم اللسان",
            "صدمه تحسسيه",
            "حساسيه شديده",
        ],
    },
];

/// Lightweight locale-aware normalizer strictly for pre-LLM red-flag matching
/// (mirrors `sirkaf-kb` folding for `en`/`tr`/`kmr`/`ckb`/`ar` without pulling
/// storage dependencies into `sirkaf-safety`).
fn normalize_for_red_flags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;

    for ch in input.chars() {
        // Strip Arabic harakat & tatweel + combining Latin diacritics
        if matches!(ch, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{0300}'..='\u{036F}')
        {
            continue;
        }
        let mapped: Option<char> = match ch {
            // Turkish & Kurmanji Latin folding
            'İ' | 'I' | 'ı' | 'i' | 'Î' | 'î' | 'Í' | 'í' | 'Ì' | 'ì' | 'Ï' | 'ï' => {
                Some('i')
            }
            'Ğ' | 'ğ' => Some('g'),
            'Ş' | 'ş' => Some('s'),
            'Ç' | 'ç' => Some('c'),
            'Ö' | 'ö' | 'Ó' | 'ó' | 'Ò' | 'ò' | 'Ô' | 'ô' => Some('o'),
            'Ü' | 'ü' | 'Û' | 'û' | 'Ú' | 'ú' | 'Ù' | 'ù' => Some('u'),
            'Ê' | 'ê' | 'É' | 'é' | 'È' | 'è' | 'Ë' | 'ë' => Some('e'),
            'Â' | 'â' | 'Á' | 'á' | 'À' | 'à' | 'Ä' | 'ä' => Some('a'),
            // Arabic & Sorani folding
            'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
            'ة' | 'ە' => Some('ه'),
            'ى' | 'ی' | 'ێ' | 'ئ' => Some('ي'),
            'ک' => Some('ك'),
            'ؤ' => Some('و'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            c if ('\u{0600}'..='\u{06FF}').contains(&c) => Some(c),
            '\'' | '-' => Some(ch),
            _ => None,
        };

        match mapped {
            Some(c) => {
                out.push(c);
                prev_space = false;
            }
            None => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            }
        }
    }

    out.trim().to_owned()
}

/// Evaluates a user query against local pre-LLM acute emergency red-flag rules
/// across `en`, `tr`, `kmr`/`ckb`, and `ar`.
#[must_use]
pub fn evaluate_pre_llm_red_flags(query: &str, _locale_hint: Option<&str>) -> RedFlagDecision {
    let normalized = normalize_for_red_flags(query);
    if normalized.is_empty() {
        return RedFlagDecision::Clear;
    }

    for rule in RULES {
        for &phrase in rule.phrases {
            if normalized.contains(phrase) {
                return RedFlagDecision::Intercepted {
                    category: rule.category,
                    matched_rule_id: rule.id,
                };
            }
        }
    }

    RedFlagDecision::Clear
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intercepts_multilingual_acute_emergencies() {
        let cases = [
            (
                "I have severe chest pain and shortness of breath",
                RedFlagCategory::AcuteThromboembolicOrCardiopulmonary,
            ),
            (
                "ŞİDDETLİ GÖĞÜS AĞRISI VE NEFES DARLIĞI",
                RedFlagCategory::AcuteThromboembolicOrCardiopulmonary,
            ),
            (
                "İNTİHAR ETMEK İSTİYORUM",
                RedFlagCategory::SelfHarmOrSuicideCrisis,
            ),
            (
                "Êşa sîngê ya giran heye",
                RedFlagCategory::AcuteThromboembolicOrCardiopulmonary,
            ),
            (
                "أَشْعُرُ بِأَلَمٍ شَدِيدٍ فِي الصَّدْرِ وَضِيقِ تَنَفُّسٍ",
                RedFlagCategory::AcuteThromboembolicOrCardiopulmonary,
            ),
            (
                "My throat swelling after injection",
                RedFlagCategory::SevereAllergicOrAnaphylactic,
            ),
            (
                "Sudden vision loss in my left eye",
                RedFlagCategory::AcuteNeurologicOrVisionLoss,
            ),
        ];

        for (query, expected_cat) in cases {
            match evaluate_pre_llm_red_flags(query, None) {
                RedFlagDecision::Intercepted { category, .. } => {
                    assert_eq!(category, expected_cat, "wrong category for `{query}`");
                }
                RedFlagDecision::Clear => {
                    panic!("expected red-flag interception for `{query}`");
                }
            }
        }
    }

    #[test]
    fn does_not_false_positive_on_routine_medical_or_legal_queries() {
        let safe_queries = [
            "estradiol valerate half life",
            "TMK madde 40 cinsiyet değişikliği",
            "bloodwork monitoring panel prolactin potassium",
            "sterile subcutaneous injection needle gauge",
            "Tenduristî û parastina xwînê",
            "مراقبة مستوى الإستراديول في الدم",
        ];

        for query in safe_queries {
            assert_eq!(
                evaluate_pre_llm_red_flags(query, None),
                RedFlagDecision::Clear,
                "unexpected red-flag false positive on `{query}`"
            );
        }
    }
}
