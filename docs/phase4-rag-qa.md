# Phase 4 — Opt-In Guarded RAG Pipeline Verification Record

> **Scope:** Verification record for **Phase 4 (Slices 4A–4D)** on branch `feat/phase4-guarded-rag`: `<150`-LOC deterministic query router, strictly extractive `rag-https` client (`ureq` + `rustls`/`ring` + `webpki-roots`), hardened post-LLM `(value, unit)` + citation verifier, adversarial mock-LLM test harness, additive UniFFI bindings, and dual-flavor (`offline` vs `standard`) Android packaging.

---

## 1. Security & Privacy Boundary Matrix

| Boundary | `offline` Flavor | `standard` Flavor |
| :--- | :--- | :--- |
| **Android Manifest Permissions (`aapt2`)** | **0 permissions** | **`android.permission.INTERNET` only** |
| **Rust `rag-https` Cargo Feature** | Compiled **out** (`ureq`/`rustls` absent from `libsirkaf_ffi.so`) | Compiled **in** (`ureq` + `rustls`/`ring` + `webpki-roots`, zero `tokio`/`hyper`/OpenSSL/`aws-lc-rs`) |
| **AI Default State** | Hidden (`View.GONE`) | **Disabled by default** (`0` network calls until user checks opt-in + accepts consent dialog + supplies `https://` URL) |
| **Consent Dialog Privacy Disclosure** | N/A | Explicit `FLAG_SECURE` dialog disclosing TLS SNI / destination IP visibility without OS-level VPN or Tor/Orbot |
| **Zero-PHI State** | All inputs `saveEnabled="false"`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, `FLAG_SECURE` | Endpoint URL, model name, optional Bearer token, and AI summaries remain strictly volatile in memory (`saveEnabled="false"`, `FLAG_SECURE`, never written to disk) |
| **Transport Hardening** | N/A | `https://`-only, `max_redirects(0)`, 10 s connect / 20 s global timeout, `<= 64 KB` response cap, `cleartextTrafficPermitted="false"` |
| **Side-by-Side Presentation** | Verbatim local KB cards | Non-authoritative verified AI summary (with `[doc_id]` citations) rendered directly above verbatim KB cards; fail-closed amber notice on rejection |

---

## 2. Deterministic Router & Adversarial Verification Results

- **Router Size (`crates/sirkaf-core/src/router.rs`):** **141 LOC** (`< 150` LOC invariant).
- **Hardened Post-LLM Verifier (`crates/sirkaf-safety/src/verifier.rs`):**
  - Normalizes Arabic-Indic (`٠–٩`), Eastern Arabic-Indic / Sorani (`۰–۹`), Arabic decimal (`٫`) / thousands (`٬`) separators, and Unicode minus (`−`).
  - Handles unary negative numbers (`-100 pg/mL` fails closed against grounded `100 pg/mL`), hour durations (`hours`/`saat`/`ساعة`), and uppercase needle gauge (`G`) units.
- **Adversarial Mock-LLM Suite (`crates/sirkaf-core/tests/rag_adversarial.rs`):**
  - **100% pre-LLM emergency interception (0 network calls)** across multilingual acute crisis cases (`en`, `tr`, `kmr`, `ar`, including expanded natural anaphylaxis phrasing in `red_flags.rs`).
  - **100% zero remote calls** on missing consent (`ConsentRequired`), cleartext/invalid URLs (`InvalidEndpoint`), expired records (`NoFreshPassages`), clock-skewed dates (`NoFreshPassages`), low retrieval confidence (`LowRetrievalConfidence`), and `!rag-https` offline builds (`NotCompiled`).
  - **100% fail-closed fallback to verbatim KB passages** on swapped units, hallucinated shared-unit range endpoints, hallucinated standalone numbers, hallucinated Arabic-Indic numerals, unary negative hallucinations, missing/forged `[doc_id]` citations, empty responses, and `> 64 KB` / malformed OpenAI JSON payloads.

---

## 3. Dual-Flavor Android Build & Packaging Audit (`./scripts/verify-android.sh`)

| Artifact | Size | Permissions (`aapt2`) | `arm64-v8a` 16 KB ELF | Status |
| :--- | ---: | :--- | :---: | :---: |
| `app-offline-arm64-v8a-release-unsigned.apk` | `3,099,775` B (`2.96 MiB`) | `0` (`versionName=0.1.0-alpha.1`) | `0x4000` (`libsirkaf_ffi.so` + `libjnidispatch.so`) | **PASS** |
| `app-offline-armeabi-v7a-release-unsigned.apk` | `2,828,883` B (`2.70 MiB`) | `0` (`versionName=0.1.0-alpha.1`) | N/A (32-bit) | **PASS** |
| `app-standard-arm64-v8a-release-unsigned.apk` | `4,819,975` B (`4.60 MiB`) | `INTERNET` only (`versionName=0.1.0-alpha.1`) | `0x4000` (`libsirkaf_ffi.so` + `libjnidispatch.so`) | **PASS** |
| `app-standard-armeabi-v7a-release-unsigned.apk` | `3,885,615` B (`3.71 MiB`) | `INTERNET` only (`versionName=0.1.0-alpha.1`) | N/A (32-bit) | **PASS** |
| `assets/seed.pack` | `122,880` B (`120 KiB`) | Deterministic SHA-256 parity | N/A | **PASS** |
