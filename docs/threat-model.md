# Sirkaf (Alpha) — Operational Security & Privacy Threat Model

> **Document Scope:** Phase 1 threat model (`PLAN.md` Slice 1B) for legacy Android hardware (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM) operated in restrictive or censored jurisdictions.

---

## 1. Security Posture, Assets & Non-Assets

Sirkaf minimizes attack surface through **Zero-PHI, Offline-First Design**:

- **Protected Assets:**
  1. **Knowledge-Pack Integrity & Freshness:** Preventing tampered, unsigned, or rolled-back clinical/legal `.pack` files from silently serving dangerous or outdated information.
  2. **Transient User Inputs & On-Screen Privacy:** Preventing shoulder surfing, Recents-switcher thumbnails, OS screenshots, or keyboard dictionary synchronization from leaking user queries or lab/calculator numbers.
  3. **Zero Unintended Network Disclosure:** Preventing background network telemetry, DNS leaks, or cleartext HTTP traffic in restrictive network environments.
  4. **Deterministic Clinical & Crisis Safety:** Preventing floating-point faults (`NaN`/overflow), LLM numeric/unit hallucinations, or missed acute medical/crisis queries.
- **Explicit Non-Assets (Never Collected or Persisted):**
  - Sirkaf stores **zero Protected Health Information (PHI)** on disk: no lab history, no dosing logs, no search history, no accounts, no analytics, no telemetry, and no crash-reporting SDKs. All calculator state is volatile in-memory only and discarded when leaving the screen.

---

## 2. Threat Matrix, Mitigations & Honest Residual Risks

| ID | Threat / Adversary | Attack Vector | Sirkaf Alpha Mitigation | Verification Gate | Honest Residual Risk |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **TM-01** | **ISP Censorship & Passive Network Observer** | DPI, DNS/IP logging, cleartext interception, or telemetry exfiltration | 100% offline-by-default operation; `offline` APK flavor disables `rag-https` at compile time and omits `android.permission.INTERNET` from `AndroidManifest.xml`; `network_security_config.xml` enforces `cleartextTrafficPermitted="false"` platform-wide; `standard` flavor requires explicit opt-in and network-boundary consent before any `https://` request (`ureq` + `rustls`/`ring`, `max_redirects(0)`, `<= 64 KB` cap). | Headless 2 GB RAM API 26/27 AVD `-tcpdump` PCAP asserts **0 outbound packets** in offline flows; manifest audit confirms zero `INTERNET` permission in `offline` flavor. | In the optional `standard` flavor when a user explicitly enables remote RAG, TLS SNI and destination IP addresses remain visible to network observers unless OS-level VPN or Tor (e.g., Orbot) is active. Disclosed verbatim in the consent dialog. |
| **TM-02** | **Compromised Mirror / Supply-Chain Tampering & Rollback** | Serving unsigned, bit-flipped, or older-version `.pack` snapshots (e.g., reverting *TMK Madde 40* legal updates) | Ed25519 signature verification over canonical manifest + SHA-256 digest of `.pack`; monotonic `pack_version` anti-rollback check against active pack metadata; atomic read-only SQLite swap; release signing keys kept air-gapped while CI tamper suites inject ephemeral test keys (`VerifierKeyConfig`). | `sirkaf-kb` tamper suite enforces **100% rejection** of unsigned, bit-flipped, manifest-mismatched, or older `pack_version` packs. | Compromising the offline release signing key would require an app update to rotate the pinned Ed25519 verifying key (`AGENTS.md` Stop Gate #2). |
| **TM-03** | **Offline Legacy Device Clock Skew** | Battery-drained Android 8/9 device resets RTC to `1970-01-01` (or earlier than `last_verified`), bypassing naive TTL expiration or triggering unsigned underflow | `sirkaf-safety::evaluate_ttl(today_utc, last_verified, review_cycle_days)` performs pure signed epoch-day arithmetic (`i64`) with zero clock syscalls; `today_utc < last_verified` returns `TtlStatus::ClockSkewSuspected` fail-closed (`is_eligible_for_rag() == false`), displays an amber clock-skew banner, and blocks AI RAG use. | `proptest` invariants prove `today < last_verified` always yields `ClockSkewSuspected` and excludes the record from RAG without panicking. | If an offline clock jumps *forward* falsely, entries conservatively appear expired (safe fail-closed direction: still viewable with amber staleness warning, excluded from RAG). |
| **TM-04** | **Casual Physical Inspection, Screenshots & Keyboard Learning** | Recents task-switcher thumbnails, accidental screenshots, or keyboard autocomplete learning sensitive queries | Activity-wide `WindowManager.LayoutParams.FLAG_SECURE` on all release screens (search, calculators, reading views); `IME_FLAG_NO_PERSONALIZED_LEARNING` on text/numeric input fields; zero on-disk history. | Release manifest/code audit + `uiautomator` / debug-hook visual QA (stripped in release builds). | The installed Sirkaf launcher icon and package ID (`org.sirkaf.app`) remain visible during physical inspection unless isolated inside Android Private Space or a Work Profile. Forensic memory extraction on an unlocked/rooted seized device is out of scope. |
| **TM-05** | **LLM Numeric/Unit Hallucination & Acute Crisis Misrouting** | Generative model invents dosages, swaps `pg/mL` vs. `pmol/L`, cites expired records, or delays emergency care | Deterministic `<150`-LOC query router runs pre-LLM acute red-flag screening first (zero network calls) alongside a persistent 1-tap Emergency & Crisis UI; stale/clock-skewed chunks excluded before ranking; composite BM25 + `>= 50%` term-coverage gate abstains locally on low confidence; fail-closed post-LLM `(value, unit)` + shared-unit range + locale-decimal + standalone-number + citation verifier falls back to verbatim KB passages. | 100% curated red-flag interception (0 network calls); 100% fail-closed blocking on mock-LLM ungrounded values/units/citations. | Pre-LLM keyword/pattern rules cannot exhaustively detect every phrasing of acute distress; therefore the persistent 1-tap Emergency/Crisis button remains permanently accessible independent of search or AI. |
| **TM-06** | **Memory Safety, Integer Overflow & Rust Supply-Chain Risk** | Unsafe memory bugs, arithmetic overflow in release builds, or vulnerable/incompatible crates | `#![forbid(unsafe_code)]` on `sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-kb-cli`; zero hand-written `unsafe` in `sirkaf-ffi`; workspace `[profile.release] overflow-checks = true`; `deny.toml` bans `serde_yaml`, `openssl*`, `aws-lc-*`, `tokio`, `hyper`, `sqlite-wasm-rs` and enforces GPL-3.0-compatible SPDX licenses; `cargo audit` + `proptest` + bounded fuzzing (`-runs=50000`). | `./scripts/verify.sh` and GitHub Actions CI run `clippy -D warnings`, `cargo deny check`, `cargo audit`, static `unsafe` checks, and dual-ABI NDK verification on every PR. | Bundled C SQLite3 (`rusqlite` `bundled`) and `ring` C/asm primitives remain inside the trusted computing base; tracked continuously via `cargo audit` and pinned `Cargo.lock`. |

---

## 3. Trust Boundaries Summary

1. **Pure Logic Boundary (`sirkaf-safety`):** Zero I/O, zero network, zero system clock, `#![forbid(unsafe_code)]`.
2. **Verified Storage Boundary (`sirkaf-kb`):** Read-only verified SQLite+FTS5 snapshot; pure-Rust locale normalization (`en`/`tr`/`kmr`/`ckb`/`ar`) avoids `unsafe` C FTS5 tokenizer registration.
3. **Optional Transport Boundary (`sirkaf-core` `rag-https`):** Compiled out entirely in `offline` builds; synchronous `ureq` + `rustls`(`ring`) behind explicit user opt-in and consent dialog in `standard` builds.
4. **Isolated FFI Boundary (`sirkaf-ffi`):** Thin Mozilla UniFFI macro glue (`jna@aar` + R8 rules + 16 KB `0x4000` ELF segment alignment on `arm64-v8a`), invoked strictly on Kotlin `Dispatchers.IO`.
