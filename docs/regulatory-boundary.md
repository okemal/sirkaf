# Sirkaf — Clinical, Regulatory, Harm-Reduction & Copyright Boundary

> **Document Scope:** Phase 1 normative boundary specification (`PLAN.md` Slice 1B). Governs all code, calculators, and knowledge-base packs shipped in Sirkaf (Alpha).

---

## 1. Non-SaMD Regulatory Positioning

Sirkaf is engineered strictly as an **offline-first reference platform and educational mathematical modeling tool**, not as regulated **Software as a Medical Device (SaMD)**:

- **US FDA 21st Century Cures Act § 3060(a) (Non-Device Clinical Decision Support / Reference Boundary):** Sirkaf displays cryptographically verified, independently reviewable reference texts (clinical standards summaries, public-domain legal statutes, and harm-reduction monitoring guides) alongside transparent, deterministic arithmetic on user-entered values. Users can independently inspect every source citation, equation, and unit factor.
- **EU Medical Device Regulation (MDR 2017/745, Art. 2(1)):** Sirkaf has no intended medical purpose of diagnosing, preventing, monitoring, predicting, prognosing, or treating disease or calculating patient-specific therapeutic regimens.

### Hard Functional Boundaries

| Allowed in Sirkaf (Alpha) | Strictly Forbidden in Sirkaf |
| :--- | :--- |
| Verbatim open/public-domain texts and original `cited_summary` passages with explicit `evidence_tier`, `source_citation`, `source_url`, and TTL status | Personalized dosing schedules, regimen prescriptions, or target-level titration advice |
| Deterministic SI laboratory unit conversions on user-entered numbers with finite/non-negative guards and extreme-value typo prompts | Diagnostic classification of user lab results or automated clinical interpretation |
| Educational population-average 3-compartment pharmacokinetic (PK) ester curves displaying prominent inter-individual variability bands (`2–3x` spread) and a blood-testing disclaimer | Claiming modeled PK curves predict an individual's actual serum hormone levels |
| Vial concentration / syringe draw-volume / dead-space / ester molecular-weight arithmetic with 10x decimal-error guards | Recommending doses, ester changes, or medical interventions |
| Vetted `tier_3_harm_reduction` safety guides: self-ordered bloodwork panels, sterile IM/SubQ injection technique, needle/dead-space specs, controlled-substance legal risk disclosures | Grey-market vendor names, purchasing links, supplier lists, or customs-evasion instructions |
| Opt-in, disabled-by-default extractive RAG strictly explaining retrieved non-expired KB passages behind a fail-closed `(value, unit)` + citation verifier | Autonomous LLM clinical math, ungrounded medical answers, or cloud PHI storage |

---

## 2. Per-Document Upstream Licensing & Copyright Matrix

Every Markdown entry in `kb/` MUST declare `jurisdiction`, `language`, `evidence_tier`, `content_mode` (`verbatim_open` vs. `cited_summary`), `license`, `source_citation`, `source_url` (`https://`), `last_verified`, and `review_cycle_days` in YAML 1.2 frontmatter (`crates/sirkaf-kb/src/schema.rs`). CI rejects violations fail-closed.

| Upstream Source / Domain | Upstream License / Legal Status | Sirkaf Compliance Policy (Enforced in CI) |
| :--- | :--- | :--- |
| **WPATH Standards of Care, Version 8 (2022)** | `CC BY-NC-ND 4.0` (forbids derivatives & translations; incompatible with `CC BY-SA 4.0`) | **Never** copy or translate verbatim. Author original `cited_summary` (`CC-BY-SA-4.0`) citing canonical DOI `10.1080/26895269.2022.2100644`. |
| **UCSF Transgender Care Guidelines (2nd ed., 2016)** | All Rights Reserved | **Never** copy or translate verbatim without written permission. Use `cited_summary` with source URL. |
| **Transfeminine Science (`transfemscience.org`)** | All Rights Reserved | **Never** copy or translate verbatim. Cite primary peer-reviewed pharmacology papers and link as secondary reference only. |
| **Community DIY Guides (e.g., `diyhrt.*`)** | Unlicensed / All Rights Reserved | **Never** copy verbatim; **never** include vendor/sourcing/purchasing links. |
| **`estrannaise.js` (`WHSAH/estrannaise.js`)** | `MIT License` (GPLv3-compatible) | Used **strictly as a secondary numerical cross-check** behind primary peer-reviewed pharmacokinetic trials—never copied blindly as ground truth. |
| **Türk Medeni Kanunu (Law No. 4721, Art. 40) & 2018 AYM Ruling (E. 2017/130, K. 2017/165)** | Public-Domain Statutory Law (`Public-Domain-Statute`) | Permitted as `verbatim_open` in `tr` with `180`-day statutory review cycle; original translations/summaries in `en`/`kmr`/`ar` marked `cited_summary`. |
| **Sirkaf Source Code (`crates/`, `android/`)** | **GNU GPLv3 (`GPL-3.0-only`)** | Uniform copyleft across Alpha; dual `MIT OR Apache-2.0` on core crates is reserved strictly if ever required for Beta iOS App Store distribution. |

---

## 3. Mandatory Human-in-the-Loop Mathematical & Medical Provenance Gate

Per `AGENTS.md` §4.2 (Stop Gate #1), **Phase 1 locks zero clinical constants, PK parameters, ester molecular weights, unit conversion factors, or sanity-alert bounds**. Before any production parameter or calculator formula merges into `crates/sirkaf-safety` in Phase 2, a **Mathematical & Primary-Literature Provenance Dossier** must be presented and explicitly approved by the human project lead covering:

1. **Clinical SI Unit Conversions & Safety Labs:** IUPAC molar masses and primary clinical reference factors (e.g., $E_2$ $M = 272.38\text{ g/mol}$, $T$ $M = 288.42\text{ g/mol}$, plus Prolactin, SHBG, LH/FSH, DHT, Hct/Hgb, K$^+$/Creatinine, ALT/AST) and non-diagnostic extreme-value typo thresholds.
2. **Ester Molecular Weights & Syringe/Dead-Space Bounds:** IUPAC/PubChem verified ester molar masses (Estradiol Valerate, Cypionate, Enanthate, Undecylate; Testosterone Enanthate, Cypionate, Undecanoate) and 10x decimal-error / high-volume sanity guards.
3. **Analytical 3-Compartment PK ODE Model:** Confluent divided-difference / $3\times 3$ lower-bidiagonal matrix-exponential stability proofs as $|k_i - k_j| \to 0$, closed-form `expm1` periodic steady-state derivation, `proptest` mass-conservation invariants, primary peer-reviewed clinical datasets (Oriowo et al. 1980, Recio et al. 1986, Kuhl 2005, Sierra-Ramírez et al. 2011), and secondary numerical cross-validation against MIT-licensed `estrannaise.js`.
