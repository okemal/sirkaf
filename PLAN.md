# PLAN.md — CompassKB (Alpha) Agentic Execution Plan

> **Schedule Model:** Dependency-ordered, gate-driven phases (schedule-independent). Assign calendar dates externally without altering phase entry/exit invariants.
> **Execution Mode:** **Google Antigravity CLI Orchestrator** (**Gemini 4 Carbon** as Planner/Reviewer; **Gemini 4 Neon** as Executor), governed by the safety invariants and stop gates in `AGENTS.md`.

---

## 1. Orchestrator Workflow Pattern

Each phase follows the same four-step, PR-gated cadence across three crate-isolated workstreams (**Workstream 1 / Engineer 1:** KB Supply Chain & Storage; **Workstream 2 / Engineer 2:** Safety Engine & Guarded AI; **Workstream 3 / Engineer 3:** Android Shell, FFI & Legacy QA). Shared root manifests (`Cargo.toml`, `rust-toolchain.toml`) and cross-crate schema/trait contracts merge first before parallel crate branches or worktree subagents fan out:

1. **Plan (Carbon Planner):** Read relevant crates/specs read-only, surface open edge cases, and lock file-level work slices with concrete pass/fail commands.
2. **Execute (Neon Executor):** Implement each scoped slice on a dedicated feature branch (in parallel via isolated worktrees where independent), running closed-loop verification commands after each change.
3. **Verify, PR & Audit (Carbon Reviewer + Automated Gates + Human Approval):** Audit completed diffs against phase exit gates and `AGENTS.md` stop gates, then open a GitHub Pull Request against `main` for human review and approval. If an issue stalls after 2–3 debugging attempts, pause and surface a minimal reproducer for human intervention (or standalone Carbon / Neon `xhigh` debugging).
4. **Reflect:** Distill any newly discovered build, NDK, FTS5, or Android quirks into `AGENTS.md` Section 5 before starting the next phase.

---

## 2. Schedule-Independent Phased Roadmap

### Phase 1 — Foundation, Workspace & Threat Model

- **Pre-Flight Check:**
  - Lock open decisions: project naming alignment (`sirkaf` repo name vs. `CompassKB` proposal codename), license structure (confirming root `LICENSE` `GPL-3.0` vs. Apache-2.0 core crates + GPLv3 app), Android UI toolkit prototype (Compose vs. XML Views), and 2–3 initial seed locales (including one non-ASCII Latin locale such as Turkish and one RTL locale).
  - Bootstrap and verify local/CI toolchain: commit `rust-toolchain.toml` pinning stable Rust + `aarch64-linux-android` + `armv7-linux-androideabi` + `clippy` + `rustfmt`; install and verify Android NDK (r28+), `cargo-deny`, `cargo-audit`, and `cargo-ndk`.
- **Work Slices:**
  - **Slice 1A (Engineer 1):** Define YAML frontmatter schema (`doc_id`, `jurisdiction`, `language`, `evidence_tier`, `content_mode`, `license`, `source_citation`, `source_url`, `last_verified`, `review_cycle_days`) and SQLite + FTS5 schema in `compass-kb`.
  - **Slice 1B (Engineer 2):** Finalize clinical/regulatory boundary doc (non-device informational reference), threat model (including `FLAG_SECURE`, IME privacy, and TLS SNI disclosures), and `compass-safety` pure-function signatures.
  - **Slice 1C (Engineer 3):** Scaffold Cargo workspace (`compass-safety`, `compass-kb`, `compass-core`, `compass-ffi`, `compass-kb-cli`), configure CI (`clippy -D warnings`, `cargo-deny`, `cargo-audit`), and verify `arm64-v8a` + `armeabi-v7a` NDK cross-compilation.
- **Objective Exit Gate:**
  - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo ndk -t arm64-v8a -t armeabi-v7a check -p compass-ffi` pass cleanly.
  - `#![forbid(unsafe_code)]` verified on all pure-logic crates; zero hand-written `unsafe` in `compass-ffi`.

---

### Phase 2 — Verified Core Safety Engine & KB Supply Chain

- **Pre-Flight Check:**
  - Confirm SI conversion constants and extensible safety-lab schema from `AGENTS.md` Section 3.
  - Confirm CI blocks `verbatim_open` entries pointing to CC BY-NC-ND or all-rights-reserved sources.
- **Work Slices:**
  - **Slice 2A (Engineer 1):** Build `compass-kb-cli` deterministic SQLite+FTS5 compiler (`serde_norway` YAML 1.2 parsing, `BTreeMap` ordering, `page_size=4096`, `secure_delete=ON`, FTS5 `optimize`, `VACUUM`), SHA-256 digester, Ed25519 manifest signer with monotonic `pack_version` + `schema_version`, GitHub Actions license + numeric-diff CI alarm, and license-compliant Tier 1/2 seed dataset.
  - **Slice 2B (Engineer 1):** Implement `compass-kb` Ed25519 verification against pinned pubkey (with parameterized test-key constructors for CI/agent tamper tests while keeping production release keys air-gapped), monotonic `pack_version` anti-rollback enforcement, atomic filesystem swap, shared pure-Rust locale search normalization (Turkish/German/Arabic) over FTS5 `unicode61 remove_diacritics 2` shadow columns, literal `OR`-tokenized query sanitization, and composite BM25 + term-coverage gate.
  - **Slice 2C (Engineer 2):** Implement `compass-safety` (SI unit conversions rejecting `NaN`/`±Inf`/negative inputs, extreme-value sanity prompts, pre-LLM emergency red-flag rules, explicit-date `today_utc` TTL + offline clock-skew fail-closed status, fail-closed `(value, unit)` + shared-unit range + locale decimal + standalone-number + citation verifier) with `proptest` suites and bounded fuzz targets (`-- -runs=50000`).
- **Objective Exit Gate:**
  - Two independent runs of `compass-kb-cli` on the same commit produce byte-identical SHA-256 digests.
  - 100% tamper and downgrade/rollback rejection on unsigned, bit-flipped, older `pack_version`, or manifest-mismatched `.pack` files.
  - Workspace release `overflow-checks = true` active; zero crashes across `proptest` and bounded fuzz runs (`-- -runs=50000`).

---

### Phase 3 — Offline Android MVP (Zero-Network Client)

- **Pre-Flight Check:**
  - Confirm Compose vs. XML Views decision from Phase 1 legacy-RAM prototype (`<= 60 MB` idle RAM ceiling).
  - Verify headless API 26/27 2 GB RAM AVD (`-tcpdump` host PCAP capture) for automated agent gates plus physical 2–3 GB RAM Android 8/9 hardware for human sign-off.
- **Work Slices:**
  - **Slice 3A (Engineer 3):** Expose synchronous `compass-core` offline search, lab-tool, and `.pack` import APIs through `compass-ffi` (UniFFI Kotlin bindings via `jna:<ver>@aar` + R8 keep-rules, invoked on `Dispatchers.IO`, with 16 KB ELF alignment verified on `arm64-v8a`).
  - **Slice 3B (Engineer 3):** Build thin Kotlin UI (`minSdk 26`, omitting `android.permission.INTERNET` in Phase 3's offline MVP) with jurisdiction/language filters, FTS5 search displaying `evidence_tier`, `source_citation`/`source_url`, and amber staleness/clock-skew banners, stateless in-memory lab tool, local `.pack` import, and a persistent one-tap Emergency & Crisis Resources button.
  - **Slice 3C (Engineer 3):** Enforce Activity-wide `FLAG_SECURE`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, and `network_security_config.xml` (`cleartextTrafficPermitted="false"`); run automated TalkBack (`uiautomator dump`) and debug-hook RTL/theme visual QA.
- **Objective Exit Gate:**
  - Split APKs `<= 15 MB` per ABI; seed `.pack <= 15 MB`; zero `INTERNET` permission in Phase 3 manifest.
  - **Automated Agent Gate:** Headless 2 GB RAM API 26/27 AVD `-tcpdump` PCAP audit records zero outbound packets, idle RAM `<= 60 MB`, and TalkBack/RTL/theme checks pass.
  - **Human Device Sign-Off:** P95 FTS5 latency `<= 50 ms` and idle RAM `<= 60 MB` confirmed on physical 2–3 GB RAM Android 8/9 hardware.

---

### Phase 4 — Opt-In Guarded RAG Pipeline

- **Pre-Flight Check:**
  - Confirm AI remains disabled by default with zero network traffic until explicitly enabled with a user-supplied OpenAI-compatible HTTPS URL.
  - Stand up deterministic local mock HTTP server for CI tests plus a team-managed stateless `llama-server` for live validation.
- **Work Slices:**
  - **Slice 4A (Engineer 2):** Implement `<150`-LOC deterministic query router in `compass-core` (red-flag short-circuit → staleness-filtered FTS5 → composite BM25 abstention gate → consent boundary).
  - **Slice 4B (Engineer 2):** Build synchronous `ureq` + `rustls` (`ring`) strictly extractive client sending only non-expired FTS5 chunks with citation IDs.
  - **Slice 4C (Engineer 2):** Harden fail-closed post-LLM `(value, unit)` + citation verifier and build adversarial mock-LLM harness (injected ungrounded numbers, swapped units, missing citations, expired-doc queries).
  - **Slice 4D (Engineer 3):** Add explicit network-boundary consent UI (warning about TLS SNI/IP visibility without OS-level VPN/Orbot) and side-by-side rendering showing the verbatim KB passage beside any non-authoritative AI summary.
- **Objective Exit Gate:**
  - 100% pre-LLM interception on the curated acute-emergency red-flag suite (zero network calls issued).
  - 100% fail-closed fallback to verbatim KB passages on injected ungrounded `(value, unit)` pairs or missing citations in mock LLM outputs.
  - Zero remote calls when composite BM25 confidence fails or matching records are expired.

---

### Phase 5 — Security Audit, Adversarial QA & Alpha Release

- **Pre-Flight Check:**
  - Freeze feature additions; lock `Cargo.lock`, Android Gradle dependencies, and NDK/Rust versions for reproducible builds.
- **Verification & Audit Suites:**
  - **Adversarial Medical & Emergency Harness:** Run 100+ curated clinical, emergency, unit-swap, and abstention test cases; require 100% pass rate on hard safety gates.
  - **Cryptographic & Supply-Chain Audit:** Verify tamper rejection, pinned Ed25519 key integrity, `cargo audit`, `cargo deny`, and per-document license compliance across all seed entries.
  - **Privacy & Legacy Hardware Sign-Off:** Re-run automated headless AVD `-tcpdump` offline PCAP audit, `FLAG_SECURE`/IME/cleartext-ban checks, and TalkBack/RTL QA, followed by human sign-off benchmarks on physical 2–3 GB RAM Android 8/9 hardware.
  - **Reproducible Split APK Release:** Build deterministic signed `arm64-v8a` and `armeabi-v7a` APKs and publish to GitHub Releases with Obtainium/F-Droid metadata, accompanied by a pre-release architecture and trust-boundary walkthrough for human sign-off.

---

## 3. Master Alpha Acceptance Scorecard

| Gate | Quantitative Target | Primary Verifier |
| :--- | :--- | :--- |
| **Split APK Footprint** | `<= 15 MB` per ABI (`arm64-v8a`, `armeabi-v7a`) | CI artifact-size check |
| **Seed KB Pack Size** | `<= 15 MB` baseline `.pack` | CI artifact-size check |
| **Legacy Search Latency** | P95 FTS5 latency `<= 50 ms` (2–3 GB RAM Android 8/9) | Instrumented device benchmark |
| **Legacy Idle Memory** | `<= 60 MB` idle RAM (2–3 GB RAM Android 8/9) | `dumpsys meminfo` profile |
| **Cryptographic Integrity** | 100% rejection of unsigned/tampered packs & manifests | `compass-kb` tamper suite |
| **Emergency Interception** | 100% pre-LLM match on curated acute-emergency suite + persistent UI button | `compass-safety` adversarial harness |
| **Post-LLM Fidelity** | 100% fail-closed blocking of injected ungrounded `(value, unit)` pairs | Mock LLM verifier harness |
| **Offline Network Privacy** | 0 outbound packets in full offline workflow | PCAP capture audit |
| **Code Safety** | Zero `unsafe` in pure-logic crates; zero `clippy -D warnings` / `cargo audit` issues | Rust CI pipeline |
