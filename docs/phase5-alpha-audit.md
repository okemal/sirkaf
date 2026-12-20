# Phase 5 — Security Audit, Adversarial QA & Alpha Release Scorecard

> **Scope:** Pre-release security/privacy audit, 125-case adversarial QA record, trust-boundary walkthrough, and Master Alpha Acceptance Scorecard (`PLAN.md` §3 Phase 5 & §4) for **Sirkaf `v0.1.0-alpha.1`**.

---

## 1. Master Alpha Acceptance Scorecard (`PLAN.md` §4)

| Gate | Quantitative Target | Measured Evidence | Status |
| :--- | :--- | :--- | :---: |
| **Split APK Footprint (`offline`)** | `<= 15 MB` per ABI | `arm64-v8a`: **`3.10 MB`** (`3,099,775` B); `armeabi-v7a`: **`2.83 MB`** (`2,828,883` B) | **PASS** |
| **Split APK Footprint (`standard`)** | `<= 15 MB` per ABI | `arm64-v8a`: **`4.82 MB`** (`4,819,975` B); `armeabi-v7a`: **`3.89 MB`** (`3,885,615` B) | **PASS** |
| **Seed KB Pack Size & Determinism** | `<= 15 MB` & byte-identical | **`120 KiB`** (`122,880` B); `sha256=50f6e9de92787dcc2aa696094203fe54816559293a851175b58a40a3048e0df2` across independent builds & APKs | **PASS** |
| **Cryptographic Integrity** | 100% rejection of unsigned / tampered / rolled-back packs | `sirkaf-kb` tamper & rollback suite + `sirkaf-core` `offline_engine`: **100% rejection**; zero production Ed25519 keys committed | **PASS** |
| **Calculator Rigor & Oversight** | 100% pass on PK confluent/mass-conservation, 10x guards & provenance dossier | Human-approved [`docs/provenance-dossier-phase2.md`](provenance-dossier-phase2.md); `sirkaf-safety` `proptest` + 60 clinical/volume/PK adversarial cases: **100% PASS** | **PASS** |
| **Emergency Interception** | 100% pre-LLM match + persistent 1-tap UI button | **24/24** acute emergency cases (`en`/`tr`/`kmr`/`ar`) intercepted with **0 network calls**; **16/16** routine queries **0% false positives**; persistent crimson Emergency bar on all screens | **PASS** |
| **Post-LLM Fidelity** | 100% fail-closed blocking of ungrounded `(value, unit)`, numbers & citations | **24/24** verifier cases (incl. Arabic-Indic/Sorani digits, unary negatives, unit swaps, forged/missing `[doc_id]`) + `rag_adversarial`: **100% PASS** | **PASS** |
| **Offline Network Privacy** | 0 outbound packets in full offline workflow | `aapt2`: **0 permissions** in `offline`, `INTERNET`-only in `standard`; emulator `-tcpdump` PCAP: **`24` B header (`0` packets)** across `offline`, `standard` default, and `standard` cleartext `http://` rejection | **PASS** |
| **Code Safety & Supply Chain** | Zero `unsafe` in logic crates; zero `clippy -D warnings` / `cargo audit` vulns | `#![forbid(unsafe_code)]` verified on all 4 logic crates; 0 hand-written `unsafe` in `sirkaf-ffi`; release `overflow-checks = true`; `cargo deny` OK; `cargo audit`: **0 vulnerabilities** (1 allowed build-only `basic-toml` warning); 16 KB (`0x4000`) ELF alignment verified on both flavors | **PASS** |
| **Legacy Idle Memory & Latency** | `<= 60 MB` idle RAM, P95 FTS5 `<= 50 ms` on 2–3 GB RAM Android 8/9 | Physical Android 16 (`arm64-v8a`, 8 GB RAM) R8 release: **`445 ms` cold launch**, **`28.8 MB` non-graphics PSS** (`2.0 MB` Java heap, `13.2 MB` Native heap; `57.6 MB` OS/GPU `EGL mtrack`). **Legacy 2–3 GB Android 8/9 physical-device benchmark remains a Human Release Sign-Off Gate (§4).** | **PENDING HUMAN LEGACY HW CHECK** |

---

## 2. 125-Case Phase 5 Adversarial Harness Summary

Declarative test vectors live in [`tests/fixtures/adversarial_vectors.json`](../tests/fixtures/adversarial_vectors.json) and execute via `cargo test -p sirkaf-core --test phase5_adversarial_100` (both offline and `--features rag-https`):

| Domain | Cases | Pass Rate | Hard Invariants Checked |
| :--- | :---: | :---: | :--- |
| Multilingual acute emergency interception (`en`/`tr`/`kmr`/`ar`) | 24 | **100%** | Pre-LLM short-circuit, exact category match, **0 network calls** |
| Routine clinical/legal non-emergency queries (`en`/`tr`/`kmr`/`ar`) | 16 | **100%** | **0%** false-positive crisis interruption |
| Clinical SI lab conversions (all 13 analytes + invalid/mismatched) | 24 | **100%** | Exact IUPAC 2021 factors, extreme-value sanity notices, negative/unit-mismatch rejection |
| Syringe volume, dead space, ester MW & 10x typo guards | 21 | **100%** | Exact draw + dead-space totals, `> 1 mL` / `> 2 mL` alerts, zero/negative rejections |
| 3-compartment PK presets + confluent/near-confluent stability | 16 | **100%** | All 5 estradiol presets (single-dose + steady-state), $k_1=k_2=k_3$ & $10^{-10}$ separation stability, finite non-negative bands |
| Fail-closed post-LLM `(value, unit)` + Arabic-Indic + citation verifier | 24 | **100%** | Unit swaps, range endpoints, standalone numbers, Arabic-Indic/Sorani digits, unary `-`, missing/forged `[doc_id]` |
| **Total Curated Adversarial Vectors** | **125** | **100%** | Exceeds `PLAN.md` §3 Phase 5 `100+` requirement |

---

## 3. Pre-Release Architecture & Trust-Boundary Walkthrough

1. **Pure Logic Core (`crates/sirkaf-safety/`):** `#![forbid(unsafe_code)]`, zero I/O, zero network, zero system clock, workspace release `overflow-checks = true`. Owns all clinical math, PK matrix-exponential ODEs, volume guards, red-flag rules, explicit-date TTL math, and post-LLM grounding verification.
2. **Verified Knowledge Storage (`crates/sirkaf-kb/`, `crates/sirkaf-kb-cli/`):** `#![forbid(unsafe_code)]` (links bundled C SQLite3). Enforces YAML 1.2 schema, per-document license policy (`verbatim_open` blocked on NC-ND/ARR sources), zero grey-market sourcing lint, deterministic byte-identical `.pack` output, Ed25519 + SHA-256 + monotonic `pack_version` anti-rollback, and pure-Rust `en`/`tr`/`kmr`/`ckb`/`ar` search folding.
3. **Deterministic Router & Feature-Gated Transport (`crates/sirkaf-core/`):** `#![forbid(unsafe_code)]`, `router.rs` is `141` LOC (`< 150` LOC). Default (`offline`) builds contain zero HTTP/TLS dependencies. Optional `rag-https` builds link synchronous `ureq` + `rustls` (`ring`) + `webpki-roots` (`https://`-only, `max_redirects(0)`, 10 s/20 s timeouts, `<= 64 KB` response cap).
4. **Isolated FFI & Dual-Flavor Android Shell (`crates/sirkaf-ffi/`, `android/`):** Zero hand-written `unsafe`, `java_8_compatible = true` (`minSdk 26`), 16 KB (`0x4000`) `arm64-v8a` ELF alignment on `libsirkaf_ffi.so` and `libjnidispatch.so`. `offline` flavor declares **0 permissions**; `standard` flavor declares **`INTERNET` only** with AI disabled by default behind a `FLAG_SECURE` TLS-SNI/IP consent dialog and Zero-PHI volatile inputs (`saveEnabled="false"`, `IME_FLAG_NO_PERSONALIZED_LEARNING`).

---

## 4. Human Maintainer Release Sign-Off Checklist (Stop Gates #2 & #4)

Before tagging `v0.1.0-alpha.1` and publishing GitHub Releases (`docs/release-signing-and-obtainium.md`):

- [x] Review this walkthrough and merge Phase 5 PR into `main`.
- [ ] (Optional, recommended before public Alpha announcement) Run signed `offline` release APK on physical 2–3 GB RAM Android 8/9 hardware to confirm P95 FTS5 latency `<= 50 ms` and idle `TOTAL PSS <= 60 MB`. *(Benchmark tooling delivered in Phase 6B — PR #22; gate awaits physical hardware.)*
- [x] Sign release split APKs (`offline` + `standard`, `arm64-v8a` + `armeabi-v7a`) using offline release keystore — done for `v0.1.0-alpha.1` (signer cert SHA-256 `539217f0…b1fa` recorded in `docs/release-signing-and-obtainium.md` §2). The production Ed25519 verifying key is now **pinned in-repo** as the build default (PR #17, Stop Gate #2 approval 2026-12-20); no per-build injection is needed.
- [x] Approve and push annotated git tag `v0.1.0-alpha.1` (Stop Gate #4) and upload signed APKs + `SHA256SUMS.txt` to GitHub Releases.
