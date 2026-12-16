#![forbid(unsafe_code)]
//! Deterministic Markdown + YAML 1.2 knowledge-pack compiler and validator CLI
//! library for Sirkaf.

use sirkaf_kb::{KbFrontmatter, KB_SCHEMA_VERSION};

/// Parses YAML 1.2 frontmatter via `serde_norway` and enforces Sirkaf's
/// structural and copyright policy invariants.
pub fn parse_and_validate_frontmatter(yaml: &str) -> Result<KbFrontmatter, String> {
    let frontmatter: KbFrontmatter =
        serde_norway::from_str(yaml).map_err(|err| format!("yaml parse error: {err}"))?;
    frontmatter
        .validate_policy()
        .map_err(|err| format!("policy validation error: {err}"))?;
    Ok(frontmatter)
}

/// Returns the knowledge-pack schema version supported by this CLI.
#[must_use]
pub const fn supported_schema_version() -> u32 {
    KB_SCHEMA_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;
    use sirkaf_kb::Bcp47Language;

    #[test]
    fn yaml12_parses_norway_code_without_boolean_coercion() {
        let yaml = r#"
doc_id: "law-no-example-001"
jurisdiction: NO
language: ar
evidence_tier: tier_2_specialist
content_mode: cited_summary
license: CC-BY-SA-4.0
source_citation: "Example Norwegian statutory reference"
source_url: "https://lovdata.no/"
last_verified: "2026-12-16"
review_cycle_days: 180
"#;
        let fm = parse_and_validate_frontmatter(yaml).unwrap();
        assert_eq!(fm.jurisdiction.as_str(), "NO");
        assert_eq!(fm.language, Bcp47Language::Ar);
    }

    #[test]
    fn yaml12_distinguishes_ar_jurisdiction_from_ar_language_and_rejects_unknown_fields() {
        let ok_yaml = r#"
doc_id: "law-ar-example-001"
jurisdiction: AR
language: ar
evidence_tier: tier_2_specialist
content_mode: cited_summary
license: CC-BY-SA-4.0
source_citation: "Example reference"
source_url: "https://example.org/ref"
last_verified: "2026-12-16"
review_cycle_days: 365
"#;
        let fm = parse_and_validate_frontmatter(ok_yaml).unwrap();
        assert_eq!(fm.jurisdiction.as_str(), "AR");
        assert_eq!(fm.language, Bcp47Language::Ar);

        let unknown_field = format!("{ok_yaml}extra_typo_field: true\n");
        assert!(parse_and_validate_frontmatter(&unknown_field).is_err());
    }
}
