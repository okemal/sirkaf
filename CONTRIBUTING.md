# Contributing to Sirkaf

Thank you for considering contributing to **Sirkaf** (`GPL-3.0`). Because Sirkaf handles healthcare reference data, deterministic pharmacology math, and legal gender-recognition procedures for vulnerable communities on legacy offline devices, every contribution is held to strict safety, licensing, privacy, and transparency standards.

Before contributing, please read our [Code of Conduct](CODE_OF_CONDUCT.md), [AGENTS.md](AGENTS.md), [docs/regulatory-boundary.md](docs/regulatory-boundary.md), and [docs/threat-model.md](docs/threat-model.md).

---

## 1. Honest Disclosure of AI / LLM Assistance

We understand that much of the Free and Open Source Software (FOSS) community holds strong and legitimate reservations about LLM-assisted code—particularly around licensing provenance, subtle bugs, security regressions, and unreviewed boilerplate. Sirkaf's position is **strict honesty and verification**:

- **Project Transparency:** As disclosed in [README.md](README.md#ai-assisted-development-disclosure), Sirkaf's initial Alpha codebase, tests, and documentation were developed with LLM coding assistance under human architectural direction, code review, and PR-gated approval.
- **Contributor Policy:**
  - **Disclose honestly:** If you used an AI/LLM coding tool to draft code, tests, translations, or documentation in a Pull Request, **state so clearly in your PR description** (which files were assisted and how you verified them).
  - **You own every line you submit:** Contributors are fully responsible for understanding, reviewing, testing, and standing behind every line in their PR. Unreviewed "drive-by AI slop" PRs will be closed without merge.
  - **Zero AI-invented clinical or legal claims:** Never use an LLM to invent, estimate, or copy clinical ranges, pharmacokinetic constants, molar masses, statutory text, or citations. Every medical/pharmacological or legal fact must be independently verified against primary peer-reviewed or statutory sources by a human contributor.
  - **Human clean-room contributions & audits are especially welcome:** Independent human code reviews, native-speaker translation reviews (`tr`, `kmr`, `ckb`, `ar`), pharmacological audits, and clean-room improvements are among the highest-value contributions you can make.

---

## 2. Ways to Contribute

- **Rust Core & Safety Engines (`crates/`):** Deterministic calculators (`sirkaf-safety`), multilingual FTS5 search & Ed25519 verification (`sirkaf-kb`), guarded RAG router (`sirkaf-core`), UniFFI bridge (`sirkaf-ffi`), and deterministic pack compiler (`sirkaf-kb-cli`).
- **Android Client (`android/`):** Lean native Kotlin XML Views UI (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`), TalkBack accessibility, Arabic RTL layout QA, light/dark contrast, and legacy 2–3 GB RAM Android 8/9 hardware testing.
- **Verified Knowledge Base & Translations (`kb/`, `android/app/src/main/res/values*/strings.xml`):**
  - Native-speaker reviews and translations for **English (`en`)**, **Turkish (`tr`)**, **Kurmanji Kurdish (`kmr` / `ckb` script folding)**, and **Arabic (`ar` RTL)**.
  - New jurisdiction/clinical/harm-reduction Markdown entries with strict YAML 1.2 frontmatter.
- **Independent Pharmacological, Legal, & Security Audits:** Checking [docs/provenance-dossier-phase2.md](docs/provenance-dossier-phase2.md), reviewing `sirkaf-kb` cryptographic verification, and expanding adversarial test vectors.

---

## 3. Non-Negotiable Contribution Rules

### Clinical, Pharmacological & Harm-Reduction Boundaries
1. **Non-SaMD (No Prescribing):** Never add personalized dosing calculators, diagnostic criteria, or treatment recommendations.
2. **Primary-Literature Provenance Gate:** Any PR introducing or changing a clinical unit conversion factor, ester molar mass, pharmacokinetic rate constant ($k_1, k_2, k_3, F/V_d$), sanity-alert threshold, or clinical reference range **must** include primary peer-reviewed literature provenance (DOI/PubChem/IUPAC 2021) and receive explicit human maintainer sign-off before merge (`AGENTS.md` §4.2 Stop Gate #1).
3. **Per-Document Licensing:**
   - **Never copy verbatim** from CC BY-NC-ND or all-rights-reserved guidelines (including **WPATH Standards of Care v8**, **UCSF Transgender Care Guidelines**, or **Transfeminine Science**) without explicit written permission.
   - Every `kb/` Markdown entry must include valid YAML 1.2 frontmatter (`doc_id`, `jurisdiction`, `language`, `evidence_tier`, `content_mode` = `verbatim_open` | `cited_summary`, `license`, `source_citation`, `source_url`, `last_verified`, `review_cycle_days`).
4. **Zero Vendor Sourcing:** Harm-reduction safety monitoring and sterile injection hygiene guides (`tier_3_harm_reduction`) are welcome. **Grey-market vendor names, purchasing links, and customs-evasion instructions are strictly forbidden** (enforced by CI in `sirkaf-kb-cli`).

### Security, Privacy & Licensing Boundaries
- **Code License:** All code contributions are licensed under **GNU GPLv3 (`GPL-3.0-only`)** (`LICENSE`).
- **Zero-PHI & Offline-First:** Never add analytics, telemetry, crash-reporting SDKs, background network jobs, or persistent on-disk storage of user queries, lab values, calculator inputs, or AI endpoint tokens.
- **Safety Invariants:** Preserve `#![forbid(unsafe_code)]` on all pure-logic crates (`sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-kb-cli`), release `overflow-checks = true`, zero `INTERNET` permission in the `offline` Android flavor, `FLAG_SECURE` on every Activity and `AlertDialog` window, and `android:saveEnabled="false"` + `IME_FLAG_NO_PERSONALIZED_LEARNING` on all inputs.
- **Stop Gates (`AGENTS.md` §4.2):** Do not introduce unapproved dependencies outside `AGENTS.md` §3, add Android manifest permissions, alter published `sirkaf-ffi` signatures, or rotate/commit Ed25519 keys without discussing and receiving maintainer approval first.

---

## 4. Development & Pull Request Workflow

1. **Fork or branch from `main`:** Create a focused feature branch (`feat/...`, `fix/...`, `docs/...`, `chore/...`). Never commit directly to `main`.
2. **Note on Git SHA-256 Object Format:** This repository uses Git's SHA-256 object format (`extensions.objectformat=sha256`, 64-character commit hashes). Use Git 2.42+ (recent standard Git on Linux/macOS/Windows handles this natively).
3. **Keep `CHANGELOG.md` updated:** Follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning 2.0.0](https://semver.org/). Add a concise bullet under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) for any user-visible, safety, FFI, or packaging change. Do not bump [VERSION](VERSION) in regular feature PRs unless cutting a release.
4. **Run the verification harnesses locally before opening a PR:**

   ```bash
   # Rust workspace: SemVer parity, forbid(unsafe_code), fmt, tests, proptest,
   # tamper suite, deterministic seed.pack, clippy -D warnings, cargo-deny,
   # cargo-audit, dual-ABI NDK check/build, and 16 KB ELF alignment
   ./scripts/verify.sh

   # Android offline + standard flavors: static Zero-PHI/privacy checks, JVM unit tests,
   # <= 15 MB split APKs, aapt2 permission & versionName audit, 16 KB ELF alignment,
   # and seed.pack digest parity
   ./scripts/verify-android.sh

   # If editing LaTeX specification or Beamer presentation slides:
   (cd project_proposal && make check && make distclean)
   (cd presentation && make check && make distclean)
   ```

5. **Open a Pull Request against `main`:**
   - Clearly summarize what changed, why, and how it was verified.
   - Include an explicit **AI-assistance disclosure** (e.g., *"AI assistance: None"* or *"AI assistance: Used `<tool>` to draft `<files>`; manually reviewed and verified via `<tests>`"*).
   - For multi-file PRs (10+ files), include a short boundary walkthrough summarizing affected crates/permissions/invariants.
   - Wait for both GitHub Actions CI jobs (`rust-verify` and `android-verify`) to pass and for human review approval.

---

## 5. Reporting Security Vulnerabilities

**Do not open a public GitHub issue for an active security or privacy vulnerability** (such as a signature-verification bypass, FFI memory bug, `FLAG_SECURE` / Zero-PHI leak, or unintended network egress in the `offline` flavor).

Instead, report vulnerabilities privately via **GitHub Security Advisories** (`Security` tab → *Report a vulnerability* on `okemal/sirkaf`) so we can reproduce, patch, and coordinate disclosure safely.
