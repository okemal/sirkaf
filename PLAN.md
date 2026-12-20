# PLAN.md — Sirkaf (Alpha) Agentic Execution Plan

> **Schedule Model:** Dependency-ordered, gate-driven phases (schedule-independent). Assign calendar dates externally without altering phase entry/exit invariants.
> **Execution Mode:** Model-agnostic, PR-gated engineering workflow (supports single-model sequential sessions, multi-agent setups, or manual contributors), governed by the safety invariants and stop gates in `AGENTS.md`.
> **Team Scaling:** Designed to be **100% solo-deliverable** (~3.5k–4.5k LOC total Alpha hand-written code) by 1 lead engineer executing workstreams sequentially, while scaling cleanly to **2–3 engineers** across decoupled crate boundaries.

---

## 1. Engineering Workflow Pattern

Each phase follows the same four-step, PR-gated cadence across three decoupled, crate-isolated workstreams (**Workstream A:** KB Supply Chain, Cryptography & Multilingual FTS5; **Workstream B:** First-Principles Pharmacology/Safety Engine & Guarded RAG; **Workstream C:** Native Android Shell, UniFFI & Legacy/Privacy QA). Shared root manifests (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) and cross-crate schema/trait contracts merge first before parallel crate branches or worktree subagents fan out:

1. **Plan & Design:** Read relevant crates/specs read-only, produce Mathematical & Primary-Literature Provenance Dossiers for any clinical/PK logic, surface open edge cases, and lock file-level work slices with concrete pass/fail commands.
2. **Implement:** Execute each scoped slice on a dedicated feature branch (sequentially or in parallel via isolated worktrees where independent), running closed-loop verification commands after each meaningful change.
3. **Verify, PR & Audit:** Audit completed diffs against phase exit gates and `AGENTS.md` stop gates, then open a GitHub Pull Request against `main` for human review and approval. If an issue stalls after 2–3 debugging attempts, pause and surface a minimal reproducer for human intervention.
4. **Reflect:** Distill any newly discovered build, NDK, FTS5, numerical, or Android quirks into `AGENTS.md` Section 5 before starting the next phase.

---

## 2. Locked Pre-Phase-1 Architecture Decisions

| Decision | Locked Alpha Choice |
| :--- | :--- |
| **Project & Crate Naming** | **Sirkaf** (*Lubunca*: "home / safe shelter"); crates `sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-ffi`, `sirkaf-kb-cli`; Android ID `org.sirkaf.app`. |
| **Code & Content Licensing** | Code: **GNU GPLv3 (`GPL-3.0`)** (reserving `MIT OR Apache-2.0` on core crates only if needed for future Beta iOS App Store distribution). Content: per-document YAML `license` (`CC-BY-SA-4.0` default for original `cited_summary`; upstream open/public-domain for `verbatim_open`). |
| **Initial Seed Jurisdictions & Languages** | Jurisdictions: `GLOBAL` (clinical/PK/harm-reduction) and `TR` (*TMK Madde 40* + 2018 AYM ruling). Languages (BCP-47): **`en` (English), `tr` (Turkish), `kmr` (Northern Kurdish / Kurmanji, plus `ckb` Sorani script folding), and `ar` (Arabic RTL)**. |
| **Harm-Reduction & Calculator Scope** | Deterministic SI lab converter, analytical 3-compartment PK curve simulator, and vial/syringe-volume/dead-space/MW calculator (all requiring primary-literature provenance + human sign-off), plus vetted harm-reduction guides (`tier_3_harm_reduction`). Strictly zero personalized dosing and zero vendor/sourcing links. |
| **Android UI Toolkit** | Classic Android XML Views + R8 shrinking (zero Compose/AndroidX runtime overhead, `~3.1 MB` offline split APK, zero-animation tabbed navigation) to preserve legacy 2–3 GB RAM performance and minimal APK footprint. |

---

## 3. Schedule-Independent Phased Roadmap

### Phase 1 — Foundation, Workspace & Threat Model *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Bootstrap and verify local/CI toolchain: commit `rust-toolchain.toml` pinning stable Rust + `aarch64-linux-android` + `armv7-linux-androideabi` + `clippy` + `rustfmt`; install and verify Android NDK (r28+), `cargo-deny`, `cargo-audit`, and `cargo-ndk`.
- **Work Slices:**
  - **Slice 1A (Workstream A):** Define YAML 1.2 frontmatter schema (`doc_id`, `jurisdiction`, `language`, `evidence_tier`, `content_mode`, `license`, `source_citation`, `source_url`, `last_verified`, `review_cycle_days`) and SQLite + FTS5 normalized shadow-column schema in `sirkaf-kb`.
  - **Slice 1B (Workstream B):** Finalize clinical/regulatory & harm-reduction boundary doc (`docs/regulatory-boundary.md`), threat model (`docs/threat-model.md`, including `FLAG_SECURE`, IME privacy, cleartext ban, and TLS SNI disclosures), and `sirkaf-safety` pure-function signatures.
  - **Slice 1C (Workstream C):** Scaffold Cargo workspace (`sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-ffi`, `sirkaf-kb-cli`), `deny.toml`, `./scripts/verify.sh`, GitHub Actions CI (`clippy -D warnings`, `cargo-deny`, `cargo-audit`), and verify `arm64-v8a` + `armeabi-v7a` NDK cross-compilation.
- **Objective Exit Gate:**
  - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo ndk -t arm64-v8a -t armeabi-v7a check -p sirkaf-ffi` pass cleanly.
  - `#![forbid(unsafe_code)]` verified on all pure-logic crates; zero hand-written `unsafe` in `sirkaf-ffi`.

---

### Phase 2 — Verified Core Safety/PK Engine & KB Supply Chain *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check (Mandatory Human Oversight Gate):**
  - Present and obtain explicit human approval on the **Mathematical & Primary-Literature Provenance Dossier** covering: (a) clinical lab SI conversion constants & ranges, (b) IUPAC/PubChem ester molecular weights & syringe volume/dead-space sanity bounds, and (c) analytical 3-compartment PK ODE confluent stability proofs, primary clinical study parameters (Oriowo 1980, Kuhl 2005, Recio/Garza-Flores 1986, Sierra-Ramírez 2011), and secondary cross-checks against MIT-licensed `estrannaise.js`.
  - Confirm CI blocks `verbatim_open` entries pointing to CC BY-NC-ND or all-rights-reserved sources (WPATH SoC 8, UCSF, *Transfeminine Science*) and blocks vendor/sourcing URLs.
- **Work Slices:**
  - **Slice 2A (Workstream A):** Build `sirkaf-kb-cli` deterministic SQLite+FTS5 compiler (`serde_norway` YAML 1.2 parsing, `BTreeMap` ordering, `page_size=4096`, `secure_delete=ON`, FTS5 `optimize`, `VACUUM`), SHA-256 digester, Ed25519 manifest signer with monotonic `pack_version` + `schema_version`, GitHub Actions license + numeric-diff CI alarm, and license-compliant multilingual seed dataset (`en`, `tr`, `kmr`, `ar`).
  - **Slice 2B (Workstream A):** Implement `sirkaf-kb` Ed25519 verification against pinned pubkey (with parameterized test-key constructors for CI/agent tamper tests while keeping production release keys air-gapped), monotonic `pack_version` anti-rollback enforcement, atomic filesystem swap, shared pure-Rust locale search normalization (`en`/`tr`/`kmr`/`ckb`/`ar`) over FTS5 `unicode61 remove_diacritics 2` shadow columns, literal `OR`-tokenized query sanitization, and composite BM25 + term-coverage gate.
  - **Slice 2C (Workstream B):** Implement `sirkaf-safety`: (1) SI unit conversions rejecting `NaN`/`±Inf`/negative inputs + extreme-value sanity prompts, (2) numerically stable 3-compartment PK evaluator (confluent divided-difference / $3\times 3$ matrix exponential + `expm1` closed-form steady state + variability quantiles), (3) concentration/syringe-volume/dead-space/MW calculator with 10x typo guards, (4) pre-LLM emergency red-flag rules, (5) explicit-date `today_utc` TTL + offline clock-skew fail-closed status, and (6) fail-closed `(value, unit)` + shared-unit range + locale decimal + standalone-number + citation verifier—all backed by `proptest` mass-conservation/round-trip suites and bounded fuzz targets (`-- -runs=50000`).
- **Objective Exit Gate:**
  - Two independent runs of `sirkaf-kb-cli` on the same commit produce byte-identical SHA-256 digests.
  - 100% tamper and downgrade/rollback rejection on unsigned, bit-flipped, older `pack_version`, or manifest-mismatched `.pack` files.
  - Workspace release `overflow-checks = true` active; zero crashes across `proptest` (including PK confluent-rate & mass-conservation properties) and bounded fuzz runs (`-- -runs=50000`).

---

### Phase 3 — Offline Android MVP (Zero-Network Client) *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Confirm Compose vs. XML Views decision from legacy-RAM prototype (`<= 60 MB` idle RAM ceiling).
  - Verify headless API 26/27 2 GB RAM AVD (`-tcpdump` host PCAP capture) for automated agent gates plus physical 2–3 GB RAM Android 8/9 hardware for human sign-off.
- **Work Slices:**
  - **Slice 3A (Workstream C):** Expose synchronous `sirkaf-core` offline search, lab/PK/volume calculators, and `.pack` import APIs through `sirkaf-ffi` (UniFFI Kotlin bindings via `jna:<ver>@aar` + R8 keep-rules, invoked on `Dispatchers.IO`, with 16 KB ELF alignment verified on `arm64-v8a`, compiled without `rag-https` Cargo feature).
  - **Slice 3B (Workstream C):** Build thin Kotlin UI (`minSdk 26`, omitting `android.permission.INTERNET` in Phase 3's offline MVP / `offline` flavor) with jurisdiction/language filters (`en`, `tr`, `kmr`, `ar` RTL), FTS5 search displaying `evidence_tier`, `source_citation`/`source_url`, and amber staleness/clock-skew banners, stateless in-memory lab/volume/PK-curve calculators, local `.pack` import, and a persistent one-tap Emergency & Crisis Resources button.
  - **Slice 3C (Workstream C):** Enforce Activity-wide `FLAG_SECURE`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, and `network_security_config.xml` (`cleartextTrafficPermitted="false"`); run automated TalkBack (`uiautomator dump`) and debug-hook RTL (`ar`)/light/dark visual QA.
- **Objective Exit Gate:**
  - Split APKs `<= 15 MB` per ABI; seed `.pack <= 15 MB`; zero `INTERNET` permission in Phase 3 manifest.
  - **Automated Agent Gate:** Headless 2 GB RAM API 26/27 AVD `-tcpdump` PCAP audit records zero outbound packets, idle RAM `<= 60 MB`, and TalkBack/RTL/theme checks pass.
  - **Human Device Sign-Off:** P95 FTS5 latency `<= 50 ms` and idle RAM `<= 60 MB` confirmed on physical 2–3 GB RAM Android 8/9 hardware.

---

### Phase 4 — Opt-In Guarded RAG Pipeline *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Confirm AI remains disabled by default (and absent from the `offline` APK flavor) with zero network traffic until explicitly enabled in the `standard` flavor with a user-supplied OpenAI-compatible HTTPS URL.
  - Stand up deterministic local mock HTTP server for CI tests plus a team-managed stateless `llama-server` for live validation.
- **Work Slices:**
  - **Slice 4A (Workstream B):** Implement `<150`-LOC deterministic query router in `sirkaf-core` (red-flag short-circuit → staleness-filtered FTS5 → composite BM25 abstention gate → consent boundary).
  - **Slice 4B (Workstream B):** Build synchronous `ureq` + `rustls` (`ring`) strictly extractive client behind `rag-https` feature sending only non-expired FTS5 chunks with citation IDs (`https://`-only, `max_redirects(0)`, strict timeouts, `<= 64 KB` response cap).
  - **Slice 4C (Workstream B):** Harden fail-closed post-LLM `(value, unit)` + range/locale/standalone-number + citation verifier and build adversarial mock-LLM harness (injected ungrounded numbers, swapped units, missing citations, expired-doc queries).
  - **Slice 4D (Workstream C):** Add explicit network-boundary consent UI (warning about TLS SNI/IP visibility without OS-level VPN/Orbot) and side-by-side rendering showing the verbatim KB passage beside any non-authoritative AI summary.
- **Objective Exit Gate:**
  - 100% pre-LLM interception on the curated acute-emergency red-flag suite (zero network calls issued).
  - 100% fail-closed fallback to verbatim KB passages on injected ungrounded `(value, unit)` pairs, standalone numbers, or missing citations in mock LLM outputs.
  - Zero remote calls when composite BM25 confidence fails or matching records are expired/clock-skewed.

---

### Phase 5 — Security Audit, Adversarial QA & Alpha Release *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Freeze feature additions; lock `Cargo.lock`, Android Gradle dependencies, and NDK/Rust versions for reproducible builds.
- **Verification & Audit Suites:**
  - **Adversarial Medical, PK & Emergency Harness:** Run 100+ curated clinical, emergency, PK-edge-case, 10x syringe-error, unit-swap, and abstention test cases across `en`/`tr`/`kmr`/`ar`; require 100% pass rate on hard safety gates.
  - **Cryptographic & Supply-Chain Audit:** Verify tamper and anti-rollback rejection, pinned Ed25519 key integrity, `cargo audit`, `cargo deny`, and per-document license + zero-vendor compliance across all seed entries.
  - **Privacy & Legacy Hardware Sign-Off:** Re-run automated headless AVD `-tcpdump` offline PCAP audit, `FLAG_SECURE`/IME/cleartext-ban checks, and TalkBack/RTL QA, followed by human sign-off benchmarks on physical 2–3 GB RAM Android 8/9 hardware.
  - **Reproducible Split APK Release:** Build deterministic signed `arm64-v8a` and `armeabi-v7a` APKs (`offline` and `standard` flavors) and publish to GitHub Releases with Obtainium/F-Droid metadata, accompanied by a pre-release architecture and trust-boundary walkthrough for human sign-off. *(Published as [`v0.1.0-alpha.1`](https://github.com/okemal/sirkaf/releases/tag/v0.1.0-alpha.1) with `SHA256SUMS.txt` and `docs/phase5-alpha-audit.md`.)*

---

### Phase 6 — Post-Alpha Polish, Clinical Expansion & Beta Readiness *(Active)*

- **Slice 6A (Android UX Navigation & Calculator/Chart Guidance — Completed via PR #13):**
  - Replace vertical single-column scrolling with a zero-animation pinned 3-tab header (`Search` | `Calculators` | `Pack`) and 3-button calculator sub-selector (`Lab SI` | `Volume` | `PK Curve`).
  - Replace the prominent full-width red bottom emergency banner with a calm, dignified, one-tap `Urgent help` outlined pill in the pinned header — keeping urgent support immediately reachable across every tab without stigmatizing or alarmist framing, while reclaiming vertical screen space.
  - Add a 1-tap `⇄ Swap units` action in Lab SI, a static `pg/mL` + `Median` + `Band` legend strip in `PkCurveView`, and collapsible non-prescriptive `How this works` explanations across all 4 locales (`en`, `tr`, `kmr`, `ar` RTL) with zero extra runtime dependencies or animations.
- **Slice 6B (Clinical Provenance, KB Growth & Legacy Hardware Sign-Off):**
  - Complete primary-literature provenance dossier and human sign-off for injectable **testosterone ester** 3-compartment PK fits (keeping SI/ester-MW/volume support active today while gating T PK curves behind provenance review). ✅ Delivered (PRs #19/#20).
  - Expand license-compliant multilingual KB packs and statutory jurisdiction coverage ✅ (DE/NL/GB + GLOBAL safety entries, PR #21), and record physical 2–3 GB RAM Android 8/9 hardware benchmark sign-off (`<= 50 ms` P95 FTS5 latency, `<= 60 MB` idle RAM). **Benchmark tooling delivered and validated** (`Benchmark.kt` debug hook + `scripts/benchmark-legacy-device.sh` + `docs/legacy-benchmark.md`); verified en route that emulated Android 8/9 is impossible on x86_64 hosts (no ARM translation in API 26–28 x86 images; `arm64-v8a` images refused by QEMU2; `armeabi-v7a` images end at API 25) — the legacy gates therefore await **physical hardware** (or an ARM-host emulator), with the harness already proven end-to-end on a modern AVD.
- **Slice 6C (Optional On-Device / Self-Hosted Extractive AI — Deferred Heavy Tier):**
  - Evaluate an optional, separate high-memory tier or self-hosted `llama-server` / on-device `LiteRT-LM` (`MedGemma-2-e4b-it`) integration strictly for capable devices, gated behind the same fail-closed `sirkaf-safety` post-LLM verifier while keeping the default `offline` APK minimal (`<= 15 MB`) and zero-permission.
- **Slice 6D (Beta Distribution & iOS):**
  - Submit F-Droid build recipe, publish reproducible signed Beta releases, and build a thin SwiftUI iOS shell over the existing UniFFI `sirkaf-ffi` contract.

---

## 4. Master Alpha Acceptance Scorecard

| Gate | Quantitative Target | Primary Verifier | `v0.1.0-alpha.1` Status |
| :--- | :--- | :--- | :--- |
| **Split APK Footprint** | `<= 15 MB` per ABI (`arm64-v8a`, `armeabi-v7a`) | CI artifact-size check | **PASS** (`~3.1 MB` offline, `~3.8 MB` standard) |
| **Seed KB Pack Size** | `<= 15 MB` baseline `.pack` | CI artifact-size check | **PASS** (`~98 KB`) |
| **Legacy Search Latency** | P95 FTS5 latency `<= 50 ms` (2–3 GB RAM Android 8/9) | Instrumented device benchmark | **Pending physical Android 8/9 hardware sign-off** |
| **Legacy Idle Memory** | `<= 60 MB` idle RAM (2–3 GB RAM Android 8/9) | `dumpsys meminfo` profile | **Verified on API 36 device (`13.5 MB` native / `2.1 MB` Java heap); pending Android 8/9 sign-off** |
| **Cryptographic Integrity** | 100% rejection of unsigned/tampered/rolled-back packs & manifests | `sirkaf-kb` tamper suite | **PASS** |
| **Calculator Rigor & Oversight** | 100% pass on PK confluent/mass-conservation & 10x volume guard suites + signed provenance dossier | `sirkaf-safety` `proptest` + human sign-off | **PASS** (Estradiol presets & IUPAC 2021 approved in Phase 2; Testosterone presets approved & delivered in Slice 6B — dossier §4, PRs #19/#20) |
| **Emergency Interception** | 100% pre-LLM match on curated acute-emergency suite + persistent UI button | `sirkaf-safety` adversarial harness | **PASS** (125/125 adversarial cases) |
| **Post-LLM Fidelity** | 100% fail-closed blocking of injected ungrounded `(value, unit)` pairs & numbers | Mock LLM verifier harness | **PASS** (100% fail-closed) |
| **Offline Network Privacy** | 0 outbound packets in full offline workflow | PCAP capture audit + `aapt2` zero-permission gate | **PASS** (0 permissions in `offline` APK) |
| **Code Safety** | Zero `unsafe` in pure-logic crates; zero `clippy -D warnings` / `cargo audit` issues | Rust CI pipeline | **PASS** |
