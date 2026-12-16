//! Shared pure-Rust multilingual search normalization (`en`, `tr`, `kmr`/`ckb`,
//! `ar`) and safe literal `OR`-tokenized FTS5 query construction.
//!
//! Solves SQLite FTS5 `unicode61 remove_diacritics 2` empirical defects
//! (`AGENTS.md` §5): Turkish `İ/I/ı` case folding, Kurmanji/Turkish-keyboard
//! `î`/`ı` cross-typing, German `ß` -> `ss`, and Arabic/Sorani diacritic,
//! tatweel, alef-hamza, and `ی`/`ێ`/`ک`/`ە` normalization without registering
//! any `unsafe` C SQLite tokenizer.

/// Normalized query tokens plus a sanitized SQLite FTS5 `MATCH` expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeFtsQuery {
    /// Sanitized double-quoted `OR`-joined FTS5 expression (empty if no valid tokens).
    pub fts5_match_expr: String,
    /// Unique normalized query tokens used for exact term-coverage scoring.
    pub tokens: Vec<String>,
}

/// Normalizes text deterministically across English, Turkish, Kurmanji/Sorani
/// Kurdish, Arabic, and German into space-separated lowercase folded tokens.
#[must_use]
pub fn normalize_for_fts(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;

    for ch in input.chars() {
        // Strip Arabic harakat (U+064B..=U+065F, U+0670), tatweel (U+0640),
        // and combining Latin diacritical marks (U+0300..=U+036F).
        if matches!(
            ch,
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{0300}'..='\u{036F}'
        ) {
            continue;
        }

        if ch == 'ß' || ch == 'ẞ' {
            out.push_str("ss");
            prev_space = false;
            continue;
        }

        let mapped: Option<char> = match ch {
            // Turkish & Kurmanji Latin folding (İ/I/ı/i/Î/î -> i, etc.)
            'İ' | 'I' | 'ı' | 'i' | 'Î' | 'î' | 'Í' | 'í' | 'Ì' | 'ì' | 'Ï' | 'ï' => {
                Some('i')
            }
            'Ğ' | 'ğ' => Some('g'),
            'Ş' | 'ş' => Some('s'),
            'Ç' | 'ç' => Some('c'),
            'Ö' | 'ö' | 'Ó' | 'ó' | 'Ò' | 'ò' | 'Ô' | 'ô' | 'Õ' | 'õ' => Some('o'),
            'Ü' | 'ü' | 'Û' | 'û' | 'Ú' | 'ú' | 'Ù' | 'ù' => Some('u'),
            'Ê' | 'ê' | 'É' | 'é' | 'È' | 'è' | 'Ë' | 'ë' => Some('e'),
            'Â' | 'â' | 'Á' | 'á' | 'À' | 'à' | 'Ä' | 'ä' | 'Ã' | 'ã' | 'Å' | 'å' => {
                Some('a')
            }
            'Ñ' | 'ñ' => Some('n'),
            // Arabic & Sorani Kurdish (ckb) folding
            'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
            'ة' | 'ە' => Some('ه'),
            'ى' | 'ی' | 'ێ' | 'ئ' => Some('ي'),
            'ک' => Some('ك'),
            'ؤ' => Some('و'),
            // Eastern Arabic / Persian numerals -> ASCII digits
            '٠' | '۰' => Some('0'),
            '١' | '۱' => Some('1'),
            '٢' | '۲' => Some('2'),
            '٣' | '۳' => Some('3'),
            '٤' | '۴' => Some('4'),
            '٥' | '۵' => Some('5'),
            '٦' | '۶' => Some('6'),
            '٧' | '۷' => Some('7'),
            '٨' | '۸' => Some('8'),
            '٩' | '۹' => Some('9'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            c if ('\u{0600}'..='\u{06FF}').contains(&c) && c.is_alphabetic() => Some(c),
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

/// Converts a raw user query into a sanitized, double-quoted literal `OR`
/// SQLite FTS5 query immune to FTS5 syntax injection (`?`, `:`, `-`, `*`, `NEAR`).
#[must_use]
pub fn build_safe_fts5_or_query(raw_query: &str) -> SafeFtsQuery {
    let normalized = normalize_for_fts(raw_query);
    let mut tokens: Vec<String> = Vec::new();
    for tok in normalized.split_whitespace() {
        if tok.is_empty() {
            continue;
        }
        if !tokens.iter().any(|existing| existing == tok) {
            tokens.push(tok.to_owned());
        }
    }

    let fts5_match_expr = tokens
        .iter()
        .map(|t| format!("\"{t}\""))
        .collect::<Vec<_>>()
        .join(" OR ");

    SafeFtsQuery {
        fts5_match_expr,
        tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_turkish_kurmanji_sorani_arabic_and_german_equivalently() {
        assert_eq!(normalize_for_fts("SAĞLIK"), normalize_for_fts("sağlık"));
        assert_eq!(normalize_for_fts("Işık"), normalize_for_fts("ışık"));
        assert_eq!(normalize_for_fts("İSTANBUL"), normalize_for_fts("istanbul"));
        assert_eq!(
            normalize_for_fts("tenduristı"),
            normalize_for_fts("Tenduristî")
        );
        assert_eq!(normalize_for_fts("Straße"), "strasse");
        assert_eq!(normalize_for_fts("صِحَّةٌ"), normalize_for_fts("صحة"));
        assert_eq!(normalize_for_fts("الإجراءات"), normalize_for_fts("الاجراءات"));
        assert_eq!(
            normalize_for_fts("تـنـدروسـتـي"),
            normalize_for_fts("تندروستي")
        );
        assert_eq!(
            normalize_for_fts("تەندروستی"),
            normalize_for_fts("تندروستي").replace("تند", "تهند")
        );
        // Sorani ی/ێ/ک/ە fold to Arabic canonical forms ي/ك/ه
        assert_eq!(normalize_for_fts("کوردێک"), normalize_for_fts("كورديك"));
    }

    #[test]
    fn builds_syntax_safe_literal_or_fts5_query() {
        let q = build_safe_fts5_or_query("What is TMK:40 (near) -sterility? \"NOT\"");
        assert_eq!(
            q.tokens,
            vec!["what", "is", "tmk", "40", "near", "sterility", "not"]
        );
        assert_eq!(
            q.fts5_match_expr,
            "\"what\" OR \"is\" OR \"tmk\" OR \"40\" OR \"near\" OR \"sterility\" OR \"not\""
        );
    }
}
