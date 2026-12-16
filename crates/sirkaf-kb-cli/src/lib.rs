#![forbid(unsafe_code)]
//! Deterministic Markdown + YAML 1.2 knowledge-pack compiler, license/zero-vendor
//! validator, and Ed25519 manifest signer library for Sirkaf.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use sirkaf_kb::{
    compile_pack_bytes_deterministic, compute_sha256_bytes, encode_hex_lower,
    sign_pack_manifest_from_seed_hex, verifier_key_from_hex, verify_pack_and_manifest,
    KbFrontmatter, PackManifest, PackSourceEntry, KB_SCHEMA_VERSION,
};
use sirkaf_safety::IsoDateUtc;

/// Substrings strictly forbidden anywhere in `kb/` Markdown bodies or URLs to
/// enforce the zero-vendor / zero-purchasing / zero-customs-evasion boundary
/// (`AGENTS.md` §1.3 & `docs/regulatory-boundary.md`).
const PROHIBITED_SOURCING_PATTERNS: &[&str] = &[
    "diyhrt.market",
    "hrt.cafe",
    "hrtcafe",
    "otokonoko",
    "astrovials",
    "voixceleste",
    "felicitas",
    "tea hrt",
    "inhousepharmacy",
    "alldaychemist",
    "customs evasion",
    "evade customs",
    "bypass customs",
    "stealth packaging",
    "buy hormones online",
    "order without prescription",
    "crypto checkout",
];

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

/// Checks Markdown content against the prohibited grey-market vendor, sourcing,
/// and customs-evasion policy fail-closed.
pub fn validate_no_prohibited_sourcing(doc_id: &str, text: &str) -> Result<(), String> {
    let lower = text.to_ascii_lowercase();
    for &pat in PROHIBITED_SOURCING_PATTERNS {
        if lower.contains(pat) {
            return Err(format!(
                "document `{doc_id}` contains prohibited vendor/sourcing/evasion term `{pat}`"
            ));
        }
    }
    Ok(())
}

/// Splits a Markdown file with leading `---` YAML 1.2 frontmatter and extracts
/// the first `# Heading` title plus trimmed verbatim body.
pub fn parse_markdown_document(raw: &str, source_label: &str) -> Result<PackSourceEntry, String> {
    let normalized_newlines = raw.replace("\r\n", "\n");
    let after_open = normalized_newlines
        .strip_prefix("---\n")
        .ok_or_else(|| format!("{source_label}: missing opening `---` YAML frontmatter fence"))?;

    let close_idx = after_open
        .find("\n---\n")
        .ok_or_else(|| format!("{source_label}: missing closing `---` YAML frontmatter fence"))?;

    let yaml_part = &after_open[..close_idx];
    let body_raw = after_open[close_idx + 5..].trim();
    if body_raw.is_empty() {
        return Err(format!("{source_label}: document body must not be empty"));
    }

    let frontmatter =
        parse_and_validate_frontmatter(yaml_part).map_err(|e| format!("{source_label}: {e}"))?;
    validate_no_prohibited_sourcing(&frontmatter.doc_id, &normalized_newlines)?;

    let mut lines = body_raw.lines();
    let first_line = lines.next().unwrap_or("").trim();
    let title_verbatim = first_line
        .strip_prefix("# ")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| {
            format!("{source_label}: body must begin with a level-1 Markdown title (`# Title`)")
        })?
        .to_owned();

    let rest_body = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
    if rest_body.is_empty() {
        return Err(format!(
            "{source_label}: body after `# Title` must not be empty"
        ));
    }

    Ok(PackSourceEntry {
        frontmatter,
        title_verbatim,
        body_verbatim: rest_body,
    })
}

/// Recursively collects and validates all `.md` files under `kb_dir` in
/// deterministic `BTreeMap` `doc_id` order, rejecting duplicate `doc_id`s.
pub fn load_kb_directory(kb_dir: &Path) -> Result<BTreeMap<String, PackSourceEntry>, String> {
    let mut md_paths = Vec::new();
    collect_markdown_files(kb_dir, &mut md_paths)?;
    md_paths.sort();

    if md_paths.is_empty() {
        return Err(format!(
            "no Markdown knowledge entries found under {}",
            kb_dir.display()
        ));
    }

    let mut entries = BTreeMap::new();
    for path in md_paths {
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("failed reading {}: {e}", path.display()))?;
        let entry = parse_markdown_document(&raw, &path.display().to_string())?;
        let doc_id = entry.frontmatter.doc_id.clone();
        if entries.insert(doc_id.clone(), entry).is_some() {
            return Err(format!(
                "duplicate doc_id `{doc_id}` detected in {}",
                path.display()
            ));
        }
    }

    Ok(entries)
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read_dir = fs::read_dir(dir)
        .map_err(|e| format!("failed reading directory {}: {e}", dir.display()))?;
    for entry_res in read_dir {
        let entry = entry_res.map_err(|e| format!("directory entry error: {e}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_markdown_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Summary produced after compiling a deterministic `.pack` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildSummary {
    pub doc_count: u32,
    pub pack_sha256_hex: String,
    pub manifest: Option<PackManifest>,
    pub verifying_pubkey_hex: Option<String>,
}

/// Compiles `kb_dir` into a deterministic SQLite+FTS5 `.pack` file at
/// `output_pack_path` and optionally signs a manifest using `signing_seed_hex`.
pub fn build_pack_from_dir(
    kb_dir: &Path,
    output_pack_path: &Path,
    pack_version: u64,
    created_utc: IsoDateUtc,
    signing_seed_hex: Option<&str>,
    manifest_out_path: Option<&Path>,
) -> Result<BuildSummary, String> {
    let entries = load_kb_directory(kb_dir)?;
    let doc_count = u32::try_from(entries.len()).map_err(|e| format!("doc_count overflow: {e}"))?;
    let bytes = compile_pack_bytes_deterministic(&entries, pack_version, created_utc)
        .map_err(|e| format!("pack compilation failed: {e}"))?;

    if let Some(parent) = output_pack_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed creating parent dir {}: {e}", parent.display()))?;
        }
    }
    fs::write(output_pack_path, &bytes)
        .map_err(|e| format!("failed writing {}: {e}", output_pack_path.display()))?;

    let sha_hex = encode_hex_lower(&compute_sha256_bytes(&bytes));

    let (manifest, pubkey_hex) = if let Some(seed_hex) = signing_seed_hex {
        let (m, pk) = sign_pack_manifest_from_seed_hex(
            seed_hex,
            &bytes,
            pack_version,
            created_utc,
            doc_count,
        )
        .map_err(|e| format!("manifest signing failed: {e}"))?;
        if let Some(m_path) = manifest_out_path {
            let json = m
                .to_json()
                .map_err(|e| format!("manifest json serialize failed: {e}"))?;
            fs::write(m_path, json)
                .map_err(|e| format!("failed writing manifest {}: {e}", m_path.display()))?;
        }
        (Some(m), Some(pk))
    } else {
        (None, None)
    };

    Ok(BuildSummary {
        doc_count,
        pack_sha256_hex: sha_hex,
        manifest,
        verifying_pubkey_hex: pubkey_hex,
    })
}

/// Verifies an on-disk `.pack` and `.manifest.json` against a 64-hex Ed25519 public key.
pub fn verify_pack_files(
    pack_path: &Path,
    manifest_path: &Path,
    pubkey_hex: &str,
    current_active_version: Option<u64>,
) -> Result<PackManifest, String> {
    let pack_bytes =
        fs::read(pack_path).map_err(|e| format!("failed reading {}: {e}", pack_path.display()))?;
    let manifest_raw = fs::read_to_string(manifest_path)
        .map_err(|e| format!("failed reading {}: {e}", manifest_path.display()))?;
    let manifest = PackManifest::from_json(&manifest_raw)
        .map_err(|e| format!("invalid manifest json: {e}"))?;
    let key_cfg = verifier_key_from_hex(pubkey_hex).map_err(|e| format!("invalid pubkey: {e}"))?;

    verify_pack_and_manifest(&pack_bytes, &manifest, key_cfg, current_active_version)
        .map_err(|e| format!("verification failed: {e}"))?;
    Ok(manifest)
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

    #[test]
    fn rejects_prohibited_vendor_sourcing_and_customs_evasion_terms() {
        let bad_md = r#"---
doc_id: "hr-global-bad-001"
jurisdiction: GLOBAL
language: en
evidence_tier: tier_3_harm_reduction
content_mode: cited_summary
license: CC-BY-SA-4.0
source_citation: "Bad example"
source_url: "https://example.org/safe"
last_verified: "2026-12-16"
review_cycle_days: 365
---
# Prohibited Content

You can find vendors on hrt.cafe or use stealth packaging to evade customs.
"#;
        let err = parse_markdown_document(bad_md, "bad.md").unwrap_err();
        assert!(err.contains("prohibited"));
    }

    #[test]
    fn seed_kb_builds_byte_identically_across_independent_runs() {
        let workspace_kb = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("kb");
        if !workspace_kb.exists() {
            return;
        }

        let tmp = std::env::temp_dir().join(format!("sirkaf_repro_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let p1 = tmp.join("run1.pack");
        let p2 = tmp.join("run2.pack");
        let m1 = tmp.join("run1.manifest.json");
        let created = IsoDateUtc::parse("2026-12-16").unwrap();
        let test_seed = "11".repeat(32);

        let s1 = build_pack_from_dir(&workspace_kb, &p1, 1, created, Some(&test_seed), Some(&m1))
            .unwrap();
        let s2 = build_pack_from_dir(&workspace_kb, &p2, 1, created, None, None).unwrap();

        assert_eq!(s1.doc_count, s2.doc_count);
        assert!(s1.doc_count >= 8, "expected multilingual seed dataset");
        assert_eq!(
            s1.pack_sha256_hex, s2.pack_sha256_hex,
            "two independent builds must be byte-identical"
        );
        assert_eq!(fs::read(&p1).unwrap(), fs::read(&p2).unwrap());

        // Verify signed manifest cleanly
        let verified =
            verify_pack_files(&p1, &m1, s1.verifying_pubkey_hex.as_deref().unwrap(), None).unwrap();
        assert_eq!(verified.pack_version, 1);

        let _ = fs::remove_dir_all(&tmp);
    }
}
