# Changelog

All notable changes to **Sirkaf** are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).

## Versioning Policy

- **Single Source of Truth:** The root [`VERSION`](VERSION) file holds the canonical SemVer 2.0.0 release string (`MAJOR.MINOR.PATCH[-PRERELEASE]`).
  - Root `Cargo.toml` (`[workspace.package].version`, inherited by all 5 workspace crates) must match `VERSION` exactly; this parity is enforced by `./scripts/verify.sh`.
  - `android/app/build.gradle.kts` reads `VERSION` directly for `versionName` and deterministically derives a monotonically increasing integer `versionCode` (`MAJOR * 1_000_000 + MINOR * 10_000 + PATCH * 100 + prerelease_offset`, where `alpha.N` = `1..49`, `beta.N` = `50..79`, `rc.N` = `80..98`, stable = `99`).
- **Pre-1.0 Alpha (`0.y.z-alpha.N`):** While `MAJOR == 0`, public FFI surfaces and UI layouts may evolve between minor releases. Clinical/pharmacokinetic constants, pinned signing keys, Android permissions, and release tags remain gated by human review per [`AGENTS.md`](AGENTS.md).
- **Independent KB Pack Versioning:** Knowledge packs carry their own monotonic integer `pack_version` (anti-rollback) and `schema_version` inside each signed manifest, independent of the application SemVer `VERSION`.
- **Contributor Workflow:** Every PR with user-visible, safety, FFI, or packaging changes must add a concise bullet under `## [Unreleased]`. When cutting a release, move `[Unreleased]` entries under a dated `## [X.Y.Z]` heading, bump `VERSION` and `Cargo.toml`, verify `./scripts/verify.sh` and `./scripts/verify-android.sh`, and tag `vX.Y.Z` after human sign-off.

---

## [Unreleased]

### Security
- **Release-Signing Documentation Corrected (`docs/release-signing-and-obtainium.md` §2):** Fixed the keystore reference that caused a real "lost keystore" scare — the Android signing key is `sirkaf-release.p12` (PKCS12) at `~/.local/share/sirkaf-keys/`, not the previously documented `.jks` — and recorded the public release-signer certificate fingerprint (`539217f0…b1fa`) with user-side `apksigner verify --print-certs` provenance-check instructions (a TM-07 fake-distribution defense). Aligned the documented signing flags with the published `v0.1.0-alpha.1` APKs (v1 JAR signing off at `minSdk 26`; v2+v3 on), documented the keystore custody policy (never regenerable — removable-media backup, passphrases stored separately from the backup), and marked `PLAN.md` Slice 6A completed (delivered via PR #13).
- **Pinned Production Ed25519 KB Verifying Key (`AGENTS.md` Stop Gate #2, human-approved):** Committed the production knowledge-pack verifying key `1f5def31…87f57cc` (SHA-256 fingerprint `11b041a6…2455f0`) as the default of `sirkaf.kb.verifyingKeyHex` in `android/app/build.gradle.kts`, so every build — including CI and F-Droid — verifies imported signed packs against the canonical key, and any rotation must land as a Code-Owner-reviewed PR plus app update. Two regression guards protect the pin: a Gradle configuration-time `require` (64 lowercase hex) and a `UiLogicTest` asserting the key reaches `BuildConfig` well-formed in both flavors. The signing seed stays outside the repo (gpg AES-256 encrypted-at-rest, tmpfs-only ceremony windows, zram-swap analysis, planned Tier-2 clean-room rotation before signed pack distribution) — documented honestly in `docs/release-signing-and-obtainium.md` §3, replacing the aspirational "air-gapped" language; TM-02 updated accordingly. `.gitignore` now blocks `*.gpg`/`sirkaf-kb-signing-seed*` artifacts from ever being committed.
- **CI Supply-Chain Hardening:** Pinned all GitHub Actions in `.github/workflows/ci.yml` to immutable full commit SHAs (`actions/checkout`, `actions/cache`, `actions/setup-java`) instead of mutable version tags, added `persist-credentials: false` to every checkout, and added explicit job-scoped `permissions: contents: read` — closing the compromised/retagged-action code-execution path in CI.
- **Coordinated Vulnerability Disclosure (`SECURITY.md`):** Added a security policy defining scope, private reporting via GitHub Security Advisories, reporter-privacy commitments, response timelines, severity matrix, and safe harbor — giving both genuine researchers and this targeted community a safe, non-public channel.
- **Import Denial-of-Service Guards (TM-Phase6):** Added fail-fast size ceilings before any unbounded read during signed-pack import — Kotlin `copyUpTo(...)` staging guard (64 MB `.pack` / 64 KB manifest, localized error in all 4 locales) plus authoritative Rust metadata re-checks in `sirkaf_core::import_verified_pack_files` (`MAX_PACK_IMPORT_BYTES` / `MAX_MANIFEST_IMPORT_BYTES`, mapped to the existing `InvalidInput` FFI error) — protecting 2–3 GB RAM legacy devices from memory-exhaustion via tricked oversized imports. No FFI signature change.
- **Gradle Distribution Integrity:** Pinned `distributionSha256Sum` (independently verified by full-download hash) in `android/gradle/wrapper/gradle-wrapper.properties` so a tampered mirror or intercepted download cannot execute modified build code.
- **Dependency Freshness (`dependabot.yml`):** Weekly Dependabot updates for `cargo`, `gradle`, and `github-actions` ecosystems (grouped minor/patch PRs) so security fixes reach `main` as small reviewable PRs instead of rotting until crisis; Dependabot also maintains the commit-SHA action pins.
- **Threat Model Extension (`docs/threat-model.md` TM-07..TM-10):** Documented targeted-community adversary classes — hostile forks & fake distribution channels, maintainer/CI account takeover, malicious-contribution social engineering, and on-device stalkerware — each with mitigations, verification gates, and honest residual risks; added §4 (defense-in-depth import guards) and §5 (recommended GitHub settings: branch protection, tag protection ruleset, passkey 2FA).
- **CODEOWNERS (`.github/CODEOWNERS`):** Initial review-ownership file (`* @okemal`, with explicit safety-critical path callouts) pending enforcement via branch protection "require review from Code Owners" (human action, see threat model §5).

### Added
- **Phase 6B — Injectable Testosterone Ester PK Presets (`AGENTS.md` Stop Gate #1, human-approved 2026-12-20):** Added `TestosteronePkPreset` (`TpIm`, `TeIm`, `TcIm`, `TuIm`) with `evaluate_testosterone_preset_curve(...)` in `sirkaf-safety`, closing the Phase 2 "Decision #4" deferral. Parameters are constrained phenomenological 3-compartment fits to primary clinical PK literature — TE: Nieschlag et al. 1976 (250 mg IM: Cmax 39.4 nmol/L, t½ 4.5 d, MRT 8.5 d, AUC 9,911 nmol·h/L); TC: identical to TE per the Schulte-Beerbühl & Nieschlag 1980 human crossover; TP: t½ 0.8 d / MRT 1.5 d / tmax ≈ 14 h (N&B *Andrology* 2010, Fujioka et al. 1986, Anderson 1993) with `d` calibrated to `Cavg,ss = 20 nmol/L` at the classic 50 mg q48h regimen; TU (tea-seed Nebido): t½ 20.9 d / Cmax ≈ 38 nmol/L / tmax 8 d (Behre et al. 1999 Phase I, PMID 10229906) with Wang et al. 2010 (n=117) steady-state cross-checks. Concentrations in SI `nmol/L` (28.8431 × ng/dL). Evidence grades `High/Moderate/ModerateLow/LowHighUncertainty` and variability bands (0.55×–1.75×, 0.50×–2.00× for TU spanning the tea-seed/castor formulation split) ship with the presets; full methodology, anchor-residual tables, the TE tmax-inconsistency analysis, and the cis-male-population limitation are recorded in `docs/provenance-dossier-phase2.md` §4. Regression suites: literature-anchor tests, <1e-9 closed-form Bateman cross-validation for all four presets, and the near-confluent TuIm pair added to the confluent cancellation suite.

### Changed
- **Android Tabbed Navigation, Calm Urgent-Help Header & Calculator/Chart Explanations (Slice 6A):** Replaced single-column scrolling with a zero-animation pinned 3-tab header (`Search` | `Calculators` | `Pack`) and 3-button calculator sub-selector (`Lab SI` | `Volume` | `PK Curve`); replaced the alarmist full-width red bottom emergency banner with a calm, neutral one-tap `Urgent help` pill in the pinned top header (reclaiming screen space while keeping urgent support one tap away and preserving automatic acute red-flag interception); added a 1-tap `⇄ Swap units` action in Lab SI, a static `pg/mL` + `Median` + `Band` legend strip in `PkCurveView`, and collapsible non-prescriptive `How this works` guides across all 4 locales (`en`, `tr`, `kmr`, `ar` RTL).
- **Roadmap & Execution Plan (`PLAN.md`):** Updated `PLAN.md` to mark Phases 1–5 complete for `v0.1.0-alpha.1`, reflect the locked classic Android XML Views architecture, add `v0.1.0-alpha.1` scorecard statuses, and document Phase 6 post-Alpha/Beta slices (UX polish, testosterone ester PK provenance, optional heavy-tier on-device/self-hosted AI evaluation, and F-Droid/iOS distribution).

### Planned
- Post-Alpha / Beta (Phase 6): Physical legacy Android 8/9 hardware benchmark sign-off, testosterone ester clinical PK fit verification, expanded jurisdictions/languages, optional heavy-tier on-device (`LiteRT-LM` / `MedGemma`) or self-hosted `llama-server` evaluation, F-Droid submission, and SwiftUI iOS shell via existing UniFFI bindings.

---

## [0.1.0-alpha.1] - 2026-12-16

First public Alpha pre-release covering **Phases 1–5** (PRs #1–#12), published with signed dual-ABI `offline` and `standard` split APKs and `SHA256SUMS.txt`.

### Added
- **Phase 5 — Security Audit, Adversarial QA & Alpha Release Readiness** (PR #11):
  - Added 125-case declarative adversarial safety/clinical/PK/emergency/verifier fixture (`tests/fixtures/adversarial_vectors.json`) and executable integration suite (`crates/sirkaf-core/tests/phase5_adversarial_100.rs`), achieving 100% pass rate across both `offline` and `rag-https` builds.
  - Added F-Droid Fastlane metadata (`fastlane/metadata/android/en-US/`), reproducible split APK signing & Obtainium release guide (`docs/release-signing-and-obtainium.md`), and the pre-release Phase 5 Security Audit & Master Alpha Acceptance Scorecard (`docs/phase5-alpha-audit.md`).
- **Community Governance & Transparency** (PR #10):
  - Added [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) with strict zero-tolerance prohibitions against transphobia, misgendering/deadnaming, homophobia, queerphobia, racism, xenophobia, sexism, ableism, harassment, doxxing, and grey-market sourcing/prescribing.
  - Added [CONTRIBUTING.md](CONTRIBUTING.md) documenting contributor workflow, honest AI-assistance disclosure expectations, clinical/legal provenance rules, verification harnesses, and private security vulnerability reporting.
  - Added an honest **AI-Assisted Development Disclosure** and governance section to [README.md](README.md).
- **Phase 4 — Opt-In Guarded RAG Pipeline (Slices 4A–4D)** (PR #9):
  - `<150`-LOC deterministic query router (`crates/sirkaf-core/src/router.rs`) enforcing strict safety ordering: pre-LLM multilingual acute emergency short-circuit (0 network calls) → explicit-date FTS5 search → staleness/clock-skew filter → composite BM25 + term-coverage confidence gate → consent boundary → fail-closed post-LLM verification.
  - Strictly extractive synchronous `ureq` + `rustls` (`ring`) + `webpki-roots` HTTPS client (`crates/sirkaf-core/src/rag.rs`, compiled only under `--features rag-https`) enforcing `https://`-only URLs, `max_redirects(0)`, strict timeouts, and a hard `<= 64 KB` response cap.
  - Hardened `sirkaf-safety` post-LLM verifier (`verifier.rs`) for Arabic-Indic / Sorani numerals (`٠–٩`, `۰–۹`), unary negative numbers, hour durations, and needle gauge (`G`) units, plus expanded anaphylaxis phrasing in `red_flags.rs` and an adversarial mock-LLM test suite (`crates/sirkaf-core/tests/rag_adversarial.rs`).
  - Additive UniFFI export `SirkafOfflineKb::query_guarded_rag(...)` and `standard` Android product flavor (`android/app/src/standard/AndroidManifest.xml` declaring `INTERNET` only; `offline` flavor stays strictly zero-permission and excludes `rag-https`), with AI disabled by default, an explicit `FLAG_SECURE` network-boundary consent dialog disclosing TLS SNI/IP visibility, volatile-only endpoint/token inputs, and side-by-side verified summary + verbatim KB rendering.
- **Phase 3 — Offline Zero-Permission Android MVP** (PR #6):
  - Offline search/import engine (`sirkaf-core`) and Mozilla UniFFI `0.33.0` bridge (`sirkaf-ffi`, `java_8_compatible = true` for `minSdk 26`, zero hand-written `unsafe`).
  - Thin native Kotlin Android client (`android/`, `minSdk 26`, `compileSdk 36`, `targetSdk 36`, Gradle 9.5.0 / AGP 9.3.1 built-in Kotlin) with classic XML Views, lightweight `PkCurveView` Canvas plot, `en`/`tr`/`kmr`/`ar` (RTL) localization, light/dark themes, persistent one-tap **Emergency & Crisis Resources** bar, and offline R8-minified dual-ABI split APKs (`3.06 MB` `arm64-v8a`, `2.79 MB` `armeabi-v7a`).
- **Phase 2 — Verified Safety/PK Calculators & Multilingual Cryptographic KB** (PR #5):
  - Primary-literature provenance dossier (`docs/provenance-dossier-phase2.md`) with exact IUPAC 2021 molar masses, PubChem CIDs, and 5 estradiol ester 3-compartment pharmacokinetic presets.
  - Pure `#![forbid(unsafe_code)]` deterministic engines in `sirkaf-safety`: clinical SI unit converter (13 analytes), numerically stable $3\times 3$ lower-bidiagonal matrix-exponential PK evaluator + `expm1` closed-form steady-state series + variability bands, syringe draw-volume / dead-space / ester molecular-weight calculator with 10x decimal-error guards, pre-LLM multilingual acute red-flag rules, explicit-date (`today_utc`) TTL & clock-skew status, and fail-closed `(value, unit)` + citation verifier.
  - `sirkaf-kb` and `sirkaf-kb-cli`: shared pure-Rust locale normalizer (`en`, `tr`, `kmr`/`ckb`, `ar`), double-quoted literal `OR` FTS5 search, composite BM25 confidence gate, Ed25519 + SHA-256 + monotonic `pack_version` anti-rollback verification, byte-identical deterministic `.pack` compiler, and 9 multilingual seed KB entries (`GLOBAL` pharmacology & harm reduction + `TR` *TMK Madde 40* / 2018 AYM ruling).
- **Phase 1 — Rust Workspace, Governance & CI** (PR #3, PR #4):
  - Five-crate `GPL-3.0-only` Rust workspace (`sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-ffi`, `sirkaf-kb-cli`) with pinned toolchain (`rust-toolchain.toml`), release `overflow-checks = true`, `cargo-deny` (`deny.toml`), `cargo-audit`, and dual-ABI (`arm64-v8a`, `armeabi-v7a`) Android NDK r28+ 16 KB ELF page-alignment verification (`scripts/verify.sh`, `.github/workflows/ci.yml`).
  - Normative `docs/regulatory-boundary.md` (Non-SaMD boundary, copyright matrix, provenance gate) and `docs/threat-model.md`.

### Changed
- **Android KB Search Cards** (PR #8): Added a zero-dependency pure-Kotlin Markdown parser and Android `SpannableStringBuilder` renderer (`MarkdownFormatter.kt`) so KB search results render headings, nested bullet/numbered lists, bold/italic emphasis, inline code, links, and muted disclaimers cleanly without raw Markdown syntax or `WebView` overhead; replaced raw snake_case metadata headers (`tier_1_clinical`, `verbatim_open`) with compact localized labels.
- **Android Calculator Outputs** (PR #8): Styled Lab Converter, Syringe Volume, and 3-Compartment PK results inside clean tinted result boxes with trailing-zero-free compact decimals (`formatCompactDecimal`), bold headline values, Peak/Trough/Mean PK summary cards, and a collapsed-by-default expandable PK data table (`Show data points (13)` / `Hide data points`) preserving TalkBack accessibility.

### Removed
- Removed the course-specific `presentation/` Beamer deck and speaker notes from the repository so the project tree stays focused on Sirkaf's software, verification suites, and technical specification (PR #12).
  - Automated Android offline verification harness (`scripts/verify-android.sh`), `android-verify` CI job, and Phase 3 emulator + physical Android 16 (`arm64-v8a`) QA record (`docs/phase3-android-qa.md`).

### Security
- Enforced `#![forbid(unsafe_code)]` on all pure-logic Rust crates and isolated UniFFI macro glue in `sirkaf-ffi`.
- Hardened the Phase 3 `offline` Android flavor with zero merged manifest permissions (`aapt2`-verified), excluded `rag-https` (`ureq`/`rustls`) from offline `.so` builds, enforced `allowBackup="false"`, `fullBackupContent="false"`, `usesCleartextTraffic="false"`, `network_security_config.xml`, `FLAG_SECURE` on both `MainActivity` and Emergency `AlertDialog` windows, `IME_FLAG_NO_PERSONALIZED_LEARNING`, and Zero-PHI non-saved view state (`saveEnabled="false"`).
- Fail-closed Ed25519 pack import verification with zero production signing keys committed to the repository.

### Documentation
- Swiss-engineering LuaLaTeX Alpha Technical Specification (`project_proposal/`) and matching 16:9 Beamer presentation deck + bilingual speaker notes (`presentation/`) (PR #1, PR #2).
- Model-agnostic contributor/agent operating contract (`AGENTS.md`) and milestone roadmap (`PLAN.md`).

[Unreleased]: https://github.com/okemal/sirkaf/compare/v0.1.0-alpha.1...HEAD
[0.1.0-alpha.1]: https://github.com/okemal/sirkaf/commits/main
