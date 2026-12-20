# AGENTS.md — Sirkaf (Alpha)

> **Scope:** Portable repository operating rules for any coding agent or human contributor (single-model sequential workflows, multi-agent planner/executor setups, or manual development) working on **Sirkaf (Alpha)** (*Lubunca*: "home / safe shelter").

---

## 1. Mission & Non-Negotiable Boundaries

**Sirkaf** is an open-source (`GPL-3.0`), offline-first, zero-cloud Android reference platform (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM legacy hardware) providing cryptographically verified clinical care references, deterministic pharmacology & harm-reduction calculators, and statutory legal gender-recognition procedures across **English (`en`), Turkish (`tr`), Kurdish (`kmr` Kurmanji + `ckb` Sorani normalization), and Arabic (`ar`)**.

1. **Platform Engineering & Educational Harm-Reduction Modeling, Not Clinical Prescribing (Non-SaMD):** Never invent personalized dosing recommendations, diagnostic criteria, or treatment plans. Deterministic calculators (clinical lab SI unit converter, analytical 3-compartment pharmacokinetic population curve evaluator with variability bands, and vial concentration / syringe volume / dead-space / ester molecular-weight calculator with 10x typo guards) operate strictly on user-entered inputs with prominent non-diagnostic disclaimers. Optional LLMs only help search and explain existing vetted reference passages and never perform clinical math.
2. **First-Principles Medical & Mathematical Verification (Human-in-the-Loop):** Never adopt constants, parameter sets, or equations blindly from third-party or community scripts. Every calculator equation, numerical method (e.g., confluent rate-constant stability, mass conservation), pharmacokinetic parameter ($k_1, k_2, k_3, F/V_d$), ester molecular weight, unit conversion factor, sanity-alert bound, and clinical reference range must be verified against **primary peer-reviewed medical/chemical literature** (using open-source tools such as MIT-licensed `estrannaise.js` strictly as secondary cross-validation benchmarks) and receive **explicit human review and approval** before production merge.
3. **Per-Document Licensing & Harm-Reduction Content Boundary:**
   - **WPATH Standards of Care, Version 8 (SoC 8)** is licensed **CC BY-NC-ND 4.0** (forbids derivatives/translations; incompatible with CC BY-SA 4.0).
   - **UCSF Transgender Care Guidelines (2nd ed., 2016)** and **Transfeminine Science (`transfemscience.org`)** are all-rights-reserved (forbid verbatim copying/translations without explicit written permission).
   - **Rule:** Never commit verbatim excerpts or translations of NC-ND or all-rights-reserved guidelines into CC BY-SA 4.0 packs without written permission. Every Markdown KB entry must declare ISO-3166-1 `jurisdiction` (`GLOBAL`, `TR`, etc.), BCP-47 `language` (`en`, `tr`, `kmr`, `ar`), `license`, and `content_mode` (`verbatim_open` vs. `cited_summary`) in YAML 1.2 frontmatter.
   - **Harm-Reduction Scope:** Vetted harm-reduction guides (`tier_3_harm_reduction`: self-ordered bloodwork monitoring panels, sterile IM/SubQ injection technique, needle/dead-space specs, and controlled-substance legal risk disclosures) are explicitly supported with clear non-prescriptive badging. **Grey-market vendor names, purchasing links, and customs-evasion instructions are strictly forbidden.**
4. **Offline-First & Zero-PHI:** Never add analytics, telemetry, crash-reporting SDKs, background network jobs, or persistent on-disk storage of user lab values, calculator schedules, or search history.

---

## 2. Agent & Contributor Operating Contract

Follow this role-based engineering discipline regardless of whether planning, implementation, and review run sequentially in one session/model or across separate agents:

- **Before Coding (Exploration & Design):**
  - Read the relevant crates, schemas, and specifications before proposing or writing changes; surface ambiguities, edge cases, and missing decisions upfront.
  - Design crate interfaces, mathematical/clinical provenance dossiers, threat-model boundaries, and file-level plans with concrete pass/fail verification commands before touching code.
  - Check Section 4.2 (**Human-Confirmation Stop Gates**) before introducing any clinical/PK constant, pinned signing key, new dependency, Android permission, or breaking FFI change.
- **During Implementation (Disciplined Execution):**
  - Implement the scoped change cleanly across files without unrequested refactors or hidden dependencies outside Section 3.
  - Run the exact verification commands in Section 4 after every meaningful change; never declare completion by reading code alone.
- **Review, Branch & PR Workflow:**
  - Implement every task on a focused feature branch from `main`, audit the completed diff against all acceptance gates and safety invariants, and open a Pull Request against `main` for human review and approval.
  - Follow **Semantic Versioning 2.0.0** and **Keep a Changelog 1.1.0**: root `VERSION` is the single source of truth (synchronized with `Cargo.toml` `[workspace.package].version` and `android/app/build.gradle.kts`, enforced in CI), and every PR with user-visible, safety, FFI, or packaging changes must add an entry under `## [Unreleased]` in `CHANGELOG.md`.
  - Sequence shared root workspace manifests (`VERSION`, `Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) and trait/schema boundary PRs ahead of parallel crate workstreams to avoid merge contention.
- **Stuck-State Escalation (Human-in-the-Loop):**
  - If a build, NDK cross-compile, CI job, or test failure persists after **2–3 concrete debugging attempts**, **stop** and report: (1) the exact failing command and error output, (2) hypotheses already ruled out, and (3) a minimal reproducer so the human maintainer can intervene or change debugging strategy.

---

## 3. Repository Layout & Crate Safety Contracts

| Path / Crate | Safety Contract | Allowed Core Dependencies | Responsibilities & Key Invariants |
| :--- | :--- | :--- | :--- |
| `crates/sirkaf-safety/` | `#![forbid(unsafe_code)]`, zero I/O, zero network, workspace `overflow-checks = true` in release | `serde` (`proptest` dev-only) | Pure deterministic clinical SI math (E2 `1 pg/mL ≈ 3.6713 pmol/L`, T `1 ng/dL ≈ 0.03467 nmol/L`; reject `NaN`/`±Inf`/negative inputs), extensible safety labs (Prolactin, SHBG, LH/FSH, DHT, Hct/Hgb, K+/Creatinine, ALT/AST), numerically stable analytical 3-compartment PK ester curve evaluator (confluent divided-difference / $3\times 3$ matrix exponential + `expm1` closed-form steady state + variability bands), vial concentration/syringe-volume/dead-space/ester-MW calculator with 10x typo guards, pre-LLM red-flag rules, explicit-date (`today_utc`) TTL + clock-skew fail-closed status, fail-closed `(value, unit)` + range/locale/standalone-number + citation verifier. |
| `crates/sirkaf-kb/` | `#![forbid(unsafe_code)]` (links bundled C SQLite3) | `rusqlite` (`default-features = false`, `bundled` + FTS5), `ed25519-dalek`, `sha2`, `serde`, `serde_json`, `sirkaf-safety` | Ed25519 + SHA-256 verification against pinned pubkey (with test-only key injection), monotonic `pack_version` anti-rollback checks, atomic read-only SQLite swaps, shared pure-Rust locale normalization (`en`, `tr`, `kmr`/`ckb`, `ar`), sanitized `OR`-tokenized FTS5 queries, composite BM25 confidence gate. |
| `crates/sirkaf-core/` | `#![forbid(unsafe_code)]`, synchronous blocking I/O only | `ureq` (`default-features = false`, `rustls-no-provider`), `rustls` (`ring`), `ring`, `webpki-roots`, `sirkaf-safety`, `sirkaf-kb` | Deterministic query router (`<150` LOC), offline search/calculator orchestration, isolated opt-in HTTPS extractive RAG client behind optional `rag-https` Cargo feature (`https://`-only, `max_redirects(0)`, strict timeouts, `<= 64 KB` response cap). **No `tokio`, `hyper`, OpenSSL, or `aws-lc-rs`.** |
| `crates/sirkaf-ffi/` | Zero hand-written `unsafe` (isolates UniFFI macro glue) | `uniffi`, `sirkaf-core` | Thin Mozilla UniFFI shim for Kotlin (Alpha) and Swift (Beta). No business logic here. |
| `crates/sirkaf-kb-cli/` | `#![forbid(unsafe_code)]` | `sirkaf-kb`, `sirkaf-safety`, `serde`, `serde_norway` | Deterministic Markdown + YAML 1.2 to SQLite+FTS5 `.pack` compiler (`BTreeMap` order, `page_size=4096`, `secure_delete=ON`, FTS5 `optimize`, `VACUUM`), license/numeric-diff validator, SHA-256 digester, and Ed25519 manifest signer with `pack_version`/`schema_version`. |
| `kb/` & `tests/fixtures/` | Version-controlled data & fixtures | Markdown + YAML 1.2, JSON/TOML | Jurisdiction/language-scoped seed entries (`GLOBAL`, `TR` *TMK Madde 40* + 2018 AYM ruling; `en`, `tr`, `kmr`, `ar`) and declarative safety/PK/locale/adversarial test vectors. |
| `android/` | Thin Native Kotlin (`minSdk 26`) | Kotlin, Android SDK | Calls Rust on `Dispatchers.IO`; inherits OS RTL (`ar`) and TalkBack; enforces Activity-wide `FLAG_SECURE`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, `network_security_config.xml` (`cleartextTrafficPermitted="false"`), persistent one-tap Emergency/Crisis button, explicit network-boundary consent dialogs, and zero `INTERNET` permission in Phase 3 offline MVP (and dedicated `offline` flavor). |
| `project_proposal/` | Reproducible LuaLaTeX docs | `sirkafreport.cls`, `biber` | Swiss-engineering technical specification report (`STIX Two` + `IBM Plex` + `Noto Sans Arabic` + `polyglossia`). |

---

## 4. Verification Loops & Mandatory Stop Gates

### 4.1 Closed-Loop Verification Commands

Record a baseline before editing and iterate until every applicable check passes with zero regressions. Cargo gates apply once the workspace is scaffolded in Phase 1; edits under `project_proposal/` must pass its `make check` audit (and `make distclean` before committing), and fuzz targets must always run with bounded iteration limits (e.g., `-- -runs=50000`) so non-interactive agent sessions never hang:

```bash
# Full automated Rust, supply-chain & dual-ABI Android NDK verification harness (Phase 1+)
./scripts/verify.sh

# Technical report verification (for edits under project_proposal/)
(cd project_proposal && make check && make distclean)

# Targeted workspace tests & property tests (Phase 1+)
cargo test --workspace
cargo test -p sirkaf-safety -- --nocapture

# Lints, dependency licenses & RustSec advisories (Phase 1+)
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo audit

# Dual-ABI Android cross-compilation (Phase 1+)
cargo ndk -t arm64-v8a -t armeabi-v7a check -p sirkaf-ffi

# Tamper-rejection & bounded fuzz suites (Phase 2+)
cargo test -p sirkaf-kb tamper
# Example bounded fuzz run: cargo +nightly fuzz run <target> -- -runs=50000
```

For Android UI, performance, and privacy changes, separate automated headless agent gates from final physical-device human sign-off:

- **Automated Headless Agent Gates:**
  - **Footprint:** Split APK `<= 15 MB` per ABI; baseline seed `.pack <= 15 MB`.
  - **Headless Legacy AVD & PCAP:** Boot an API 26/27 AVD (`hw.ramSize=2048`) with `-tcpdump` host PCAP capture (assert 0 app-originated outbound packets in offline flows) and `adb shell dumpsys meminfo` (`<= 60 MB` idle RAM).
  - **Accessibility & Visual QA:** Inspect `uiautomator dump` TalkBack hierarchies plus non-release debug/instrumentation RTL (`ar`)/light/dark screenshot checks (release builds enforce Activity-wide `FLAG_SECURE`, which blanks `adb screencap`).
- **Human Physical-Device Sign-Off Gate:** Re-verify P95 FTS5 latency (`<= 50 ms`), idle RAM (`<= 60 MB`), and visual/TalkBack usability on physical 2–3 GB RAM Android 8/9 hardware before milestone sign-off.

### 4.2 Human-Confirmation Stop Gates

Pause and request explicit user approval before:

1. Implementing, modifying, or locking any `tier_1_clinical` / harm-reduction medical parameter, calculator formula, pharmacokinetic rate constant ($k_1, k_2, k_3, F/V_d$), ester molecular weight, unit conversion factor, sanity-alert bound, or clinical reference range (**must first present a Mathematical & Primary-Literature Provenance Dossier for human review**).
2. Rotating, replacing, or adding compile-time pinned Ed25519 public keys.
3. Adding crates to `Cargo.toml` outside the pre-approved Allowed Core Dependencies table in Section 3, adding Android manifest permissions, or modifying published `crates/sirkaf-ffi/` FFI signatures.
4. Running destructive git commands, publishing release tags, or changing CI branch-protection / `CODEOWNERS` rules.

---

## 5. Known Repo Quirks & Post-Run Reflection

Keep this section updated after complex sessions when non-obvious build, tokenizer, numerical, or platform quirks are discovered (and package repeatable multi-step workflows into reusable project skills when warranted):

- **UniFFI vs. `#![forbid(unsafe_code)]`:** Do not place `#![forbid(unsafe_code)]` in `crates/sirkaf-ffi/src/lib.rs`; `uniffi::setup_scaffolding!()` emits `unsafe` glue that fails under `forbid`. Keep `forbid` strictly on the pure-logic crates.
- **SQLite FTS5 `bm25()` Sign Convention:** FTS5 returns **negative** floats where more negative values indicate stronger matches. Evaluate abstention using query-length-normalized `|bm25()|` combined with minimum query-term coverage ratio.
- **32-Bit `armeabi-v7a` TLS:** Use `rustls` with `ring` (no OpenSSL or `aws-lc-rs`) and run dual-ABI NDK checks on every dependency update.
- **Large-Diff Sanity Checks:** After multi-file runs spanning 10+ files, summarize boundary changes (or provide a concise architecture walkthrough) for human review before merging.
- **Git SHA-256 Object Format (`extensions.objectformat=sha256`):** This repository uses 64-character SHA-256 Git OIDs. Never hardcode 40-character SHA-1 commit-hash regexes or introduce CI/build tools linking older `libgit2` versions lacking SHA-256 support. In GitHub Actions, use `actions/checkout@v7` with step-scoped `env: GIT_DEFAULT_HASH: sha256` (do not set `GIT_DEFAULT_HASH` job-wide so SHA-1 third-party repos such as `RustSec/advisory-db` still clone cleanly).
- **SQLite FTS5 `unicode61` Locale Limits (`tr`/`kmr`/`ckb`/`ar`) & `1e-6` IDF Floor:** Built-in `unicode61 remove_diacritics 2` does not fold Turkish `I`/`ı` (`SAĞLIK` vs. `sağlık`, `Işık` vs. `ışık`), Turkish-keyboard Kurmanji cross-typing (`tenduristı` vs. `Tenduristî`), German `ß` -> `ss`, or non-Latin Arabic/Sorani diacritics, alef-hamza, tatweel, or `ی`/`ێ`/`ک`/`ە` variants, and clamps BM25 IDF to `1e-6` whenever a term appears in `>= 50%` of corpus rows. Always pair FTS5 with shared pure-Rust locale pre-normalization on shadow columns and double-quoted literal `OR`-joined query tokenization.
- **3-Compartment Bateman Confluent Cancellation:** When two pharmacokinetic rate constants are equal or nearly equal ($|k_i - k_j| \to 0$), naive partial-fraction Bateman formulas suffer IEEE-754 catastrophic cancellation or divide-by-zero (`NaN`). Always evaluate via confluent divided differences or the exact $3\times 3$ bidiagonal matrix exponential + `f64::exp_m1` closed-form steady-state geometric series, verified with `proptest` mass-conservation invariants.
- **2026 Rust Crate Feature & Advisory Traps:** `serde_yaml` is officially deprecated (`RUSTSEC-2024-0320`; use `serde_norway`); `ureq 3.x` defaults to `aws-lc-rs` (must set `default-features = false` with `rustls-no-provider` + `ring`); `rustls 0.23.49+` defaults to `aws_lc_rs` (must set `default-features = false, features = ["ring", "std", "tls12"]` and add scoped `#[allow(deprecated)]` on `rustls::crypto::ring::default_provider()`); `rusqlite 0.44+` defaults to `ffi-sqlite-wasm-rs` (must set `default-features = false, features = ["bundled"]`); `ed25519-dalek 3.0` and `sha2 0.11` use `"alloc"` instead of `"std"`; keep workspace `edition = "2021"` for `uniffi 0.33.0` macro scaffolding; allow `MPL-2.0` (`uniffi`), `CDLA-Permissive-2.0` (`webpki-roots`), and `allow-wildcard-paths = true` (local workspace path crates) in `deny.toml`.
- **Android UniFFI JNA `@aar`, R8, `cargo-ndk 4.x`, `minSdk 26` & 16 KB ELF Page Alignment:** Always depend on `net.java.dev.jna:jna:<version>@aar` (never desktop `jna.jar`), configure JNA/UniFFI R8 `-keep` rules when minification is enabled, pass `--platform 26` (never `-p 26`, which `cargo-ndk 4.x` parses as Cargo `--package`), and verify `0x4000` (16 KB) ELF segment alignment on `arm64-v8a` `.so` outputs (`libsirkaf_ffi.so` and `libjnidispatch.so`) under NDK r28+. Set `java_8_compatible = true` in `crates/sirkaf-ffi/uniffi.toml` so UniFFI 0.33 Kotlin bindings avoid `java.lang.ref.Cleaner` (API 33) and `Reference.reachabilityFence` (API 28) on `minSdk 26`, avoid naming UniFFI error enum fields `message` (collides with Kotlin `Throwable.message`; use `detail`), and under AGP 9.3+ rely on built-in Kotlin (do not apply legacy `org.jetbrains.kotlin.android`). Keep `FLAG_SECURE` applied to both `Activity.window` and every `AlertDialog.window`, set `android:saveEnabled="false"` + `isSaveEnabled = false` on all user inputs, and never serialize calculator/PK state into `onSaveInstanceState` Bundles (Zero-PHI). Keep `offline` and `standard` flavor `cargo-ndk` builds isolated via separate `--target-dir` (`target/android-standard`) and flavor-specific `jniLibs` sourceSets so `offline` never links `rag-https`, and in bash scripts under `set -o pipefail` drain `aapt2 dump badging` with `awk 'NR == 1 { print }'` instead of `head -n 1` to avoid `SIGPIPE` (`141`).
- **LuaLaTeX `polyglossia` + Beamer `unicode-math` & Arabic/`mathtools`:** Always pass `professionalfonts` to `beamer` when using `unicode-math`, place `polyglossia` + `\arabicfont` after `fontspec` setup, and avoid Turkish `babel` active `=` shorthands which break `tikz`/`pgfplots`/`tabularray` key-value syntax. Under TeX Live 2026, `polyglossia`'s Arabic module loads `luabidi`, which breaks `mathtools`'s `align` (`\MH_let:NwN` undefined); keep `polyglossia` on `english` + `turkish` and render inline Arabic/Sorani RTL via native LuaHBTeX HarfBuzz (`\textdir TRT\arabicfont`, keeping ASCII `/` outside `\textarabic{...}`).
- **CI Supply-Chain Pins, Dependabot & Gradle Wrapper Checksum:** All GitHub Actions are pinned to **full commit SHAs** with `# vX` comments in `.github/workflows/ci.yml` — never revert them to mutable tags; Dependabot (`.github/dependabot.yml`, `github-actions` ecosystem) rewrites both the SHA and the version comment when updating. `android/gradle/wrapper/gradle-wrapper.properties` carries `distributionSha256Sum`; on every Gradle upgrade, refresh it from `https://services.gradle.org/distributions/gradle-X.Y.Z-all.zip.sha256` (and prefer re-verifying via a full download + `sha256sum`), otherwise every `./gradlew` run fails checksum validation. The pack-import DoS ceilings exist in **two layers that must stay in sync**: Kotlin `MAX_PACK_IMPORT_BYTES`/`MAX_MANIFEST_IMPORT_BYTES` (64 MB / 64 KB, `MainActivity.kt` companion) and Rust `sirkaf_core::MAX_PACK_IMPORT_BYTES`/`MAX_MANIFEST_IMPORT_BYTES` (`offline.rs`) — change them together, keeping the Rust layer authoritative.
- **Legacy AVD / ARM-Emulation Reality (verified 2026-12-20):** Sirkaf ships ARM-only native libs (`arm64-v8a`, `armeabi-v7a`), and on **x86_64 hosts there is NO way to emulate Android 8/9 for them**: API 26–28 `x86`/`x86_64` images have no ARM translation (install fails `INSTALL_FAILED_NO_MATCHING_ABIS`; `android-27;google_apis;x86_64` is no longer published), `armeabi-v7a` images stop at API 25 (below `minSdk 26`), and API 26/27 `arm64-v8a` images are refused by the emulator outright (`FATAL: QEMU2 emulator does not support arm64 CPU architecture`). ARM translation on x86 emulators starts only with API 30+ images — modern x86_64 AVDs are for harness validation only. Emulated Android 8/9 requires an **ARM host** (Apple Silicon / ARM Linux) running the `arm64-v8a` image natively; the scorecard's legacy gates close only on physical hardware. Regenerate UniFFI Kotlin bindings with `uniffi-bindgen generate --language kotlin --config crates/sirkaf-ffi/uniffi.toml <cdylib>` — **the `--config` flag is mandatory in library mode**, otherwise `java_8_compatible = true` is silently dropped and the bindings regenerate with API 33 `java.lang.ref.Cleaner` calls that crash `minSdk 26`. The production Ed25519 KB verifying key is pinned in `android/app/build.gradle.kts` (`PRODUCTION_KB_VERIFYING_KEY_HEX`, format-guarded by a configuration-time `require` + `UiLogicTest` BuildConfig check); rotating it is Stop Gate #2 (reviewed PR + app update), and its seed-storage/rotation policy lives in `docs/release-signing-and-obtainium.md` §3.
