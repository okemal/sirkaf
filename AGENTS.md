# AGENTS.md — CompassKB (Alpha)

> **Scope:** Repository operating rules for **Google Antigravity CLI Orchestrator mode** (**Gemini 4 Carbon** as Planner/Reviewer; **Gemini 4 Neon** as Executor) working on **CompassKB (Alpha)**.

---

## 1. Mission & Non-Negotiable Boundaries

**CompassKB** is an open-source, offline-first, zero-cloud Android reference platform (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM legacy hardware) providing cryptographically verified clinical care references and statutory legal gender-recognition procedures.

1. **Platform Engineering, Not Clinical Authorship:** Never invent dosing rules, diagnostic criteria, or treatment recommendations. Lab tools are strictly informational (exact SI unit conversion + verbatim published reference ranges with non-diagnostic disclaimers) to remain outside Software as a Medical Device (SaMD) scope.
2. **Per-Document Licensing Compliance:**
   - **WPATH Standards of Care, Version 8 (SoC 8)** is licensed **CC BY-NC-ND 4.0** (forbids derivatives/translations; incompatible with CC BY-SA 4.0).
   - **UCSF Transgender Care Guidelines (2nd ed., 2016)** are all-rights-reserved (The Regents of the University of California).
   - **Rule:** Never commit verbatim excerpts or translations of NC-ND or all-rights-reserved guidelines into CC BY-SA 4.0 packs without written permission. Every Markdown KB entry must declare `license` and `content_mode` (`verbatim_open` vs. `cited_summary`) in YAML frontmatter.
3. **Offline-First & Zero-PHI:** Never add analytics, telemetry, crash-reporting SDKs, background network jobs, or persistent on-disk storage of user lab inputs or search history.

---

## 2. Antigravity Orchestrator Operating Contract

Orchestrator mode runs a fixed planner/executor reasoning configuration; agents cannot dynamically change their own model or `thinking_level`. Operate cleanly within your assigned role:

- **Planner (Gemini 4 Carbon):**
  - Explore the codebase read-only before proposing changes; surface ambiguities, edge cases, and missing decisions upfront.
  - Design crate interfaces, threat-model boundaries, and file-level plans with concrete pass/fail verification commands for every step.
  - Review completed executor diffs against the acceptance gates and safety invariants before approving a phase.
- **Executor (Gemini 4 Neon):**
  - Implement the approved plan cleanly across files without redundant reads or unrequested refactors.
  - Run the exact verification commands in Section 4 after every meaningful change; never declare completion by reading code alone.
- **Stuck-State Escalation (Human-in-the-Loop):**
  - If a build, NDK cross-compile, or test failure persists after **2–3 concrete debugging attempts**, **stop** and report: (1) the exact failing command and error output, (2) hypotheses already ruled out, and (3) a minimal reproducer so the user can intervene or switch to standalone Carbon or Neon (`xhigh`).

---

## 3. Repository Layout & Crate Safety Contracts

| Path / Crate | Safety Contract | Allowed Core Dependencies | Responsibilities & Key Invariants |
| :--- | :--- | :--- | :--- |
| `crates/compass-safety/` | `#![forbid(unsafe_code)]`, zero I/O, zero network, `overflow-checks = true` in release | `serde` (`proptest` dev-only) | Pure deterministic clinical SI math (E2 `1 pg/mL ≈ 3.6713 pmol/L`, T `1 ng/dL ≈ 0.03467 nmol/L`), extensible safety-lab schema (hematocrit/hemoglobin, potassium/creatinine), pre-LLM red-flag rules, TTL staleness, fail-closed `(value, unit)` + citation verifier. |
| `crates/compass-kb/` | `#![forbid(unsafe_code)]` (links bundled C SQLite3) | `rusqlite` (bundled + FTS5), `ed25519-dalek`, `sha2`, `serde_json` | Ed25519 + SHA-256 verification against pinned pubkey, atomic read-only SQLite swaps, language-aware FTS5 (`unicode61 remove_diacritics 2` / `trigram`), composite BM25 confidence gate. |
| `crates/compass-core/` | `#![forbid(unsafe_code)]`, synchronous blocking I/O only | `ureq`, `rustls` (`ring`), `compass-safety`, `compass-kb` | Deterministic query router (`<150` LOC), offline search/lab orchestration, isolated opt-in HTTPS extractive RAG client. **No `tokio`, `hyper`, or OpenSSL.** |
| `crates/compass-ffi/` | Zero hand-written `unsafe` (isolates UniFFI macro glue) | `uniffi`, `compass-core` | Thin Mozilla UniFFI shim for Kotlin (Alpha) and Swift (Beta). No business logic here. |
| `crates/compass-kb-cli/` | `#![forbid(unsafe_code)]` | `compass-kb`, `serde_yaml` | Deterministic Markdown+YAML to SQLite+FTS5 `.pack` compiler, SHA-256 digester, and Ed25519 manifest signer. |
| `android/` | Thin Native Kotlin (`minSdk 26`) | Kotlin, Android SDK | Calls Rust on `Dispatchers.IO`; inherits OS RTL and TalkBack; enforces `FLAG_SECURE`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, persistent one-tap Emergency/Crisis button, and explicit network-boundary consent dialogs. |

---

## 4. Verification Loops & Mandatory Stop Gates

### 4.1 Closed-Loop Verification Commands

Record a baseline before editing and iterate until every applicable check passes with zero regressions:

```bash
# Workspace tests & property tests
cargo test --workspace
cargo test -p compass-safety -- --nocapture

# Lints, dependency licenses & RustSec advisories
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo audit

# Dual-ABI Android cross-compilation
cargo ndk -t arm64-v8a -t armeabi-v7a check -p compass-ffi

# Tamper-rejection suite
cargo test -p compass-kb tamper
```

For Android UI, performance, and privacy changes, also verify:

- **Footprint:** Split APK `<= 15 MB` per ABI; baseline seed `.pack <= 15 MB`.
- **Legacy Budgets (2–3 GB RAM, Android 8/9):** P95 FTS5 latency `<= 50 ms`; idle RAM `<= 60 MB`.
- **Network Privacy:** Zero outbound packets in full offline PCAP capture.
- **Visual & Accessibility QA:** Inspect rendered RTL/light/dark screenshots and TalkBack hierarchy dumps to catch clipped labels or missing content descriptions.

### 4.2 Human-Confirmation Stop Gates

Pause and request explicit user approval before:

1. Modifying any `tier_1_clinical` KB document, numeric constant, unit conversion factor, or clinical reference range.
2. Rotating, replacing, or adding compile-time pinned Ed25519 public keys.
3. Adding new crates to `Cargo.toml`, adding Android manifest permissions, or editing `crates/compass-ffi/` scaffolding.
4. Running destructive git commands, publishing release tags, or changing CI branch-protection / `CODEOWNERS` rules.

---

## 5. Known Repo Quirks & Post-Run Reflection

Keep this section updated after complex sessions when non-obvious build, tokenizer, or platform quirks are discovered (and package repeatable multi-step workflows into reusable project skills when warranted):

- **UniFFI vs. `#![forbid(unsafe_code)]`:** Do not place `#![forbid(unsafe_code)]` in `crates/compass-ffi/src/lib.rs`; `uniffi::setup_scaffolding!()` emits `unsafe` glue that fails under `forbid`. Keep `forbid` strictly on the pure-logic crates.
- **SQLite FTS5 `bm25()` Sign Convention:** FTS5 returns **negative** floats where more negative values indicate stronger matches. Evaluate abstention using query-length-normalized `|bm25()|` combined with minimum query-term coverage ratio.
- **32-Bit `armeabi-v7a` TLS:** Use `rustls` with `ring` (no OpenSSL) and run dual-ABI NDK checks on every dependency update.
- **Large-Diff Sanity Checks:** After multi-file runs spanning 10+ files, summarize boundary changes (or provide a concise architecture walkthrough) for human review before merging.
