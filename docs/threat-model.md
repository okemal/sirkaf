# Sirkaf (Alpha) — Operational Security & Privacy Threat Model

> **Document Scope:** Phase 1 threat model (`PLAN.md` Slice 1B) for legacy Android hardware (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM) operated in restrictive or censored jurisdictions.
>
> **Revision:** Extended with targeted-community adversary classes **TM-07..TM-10** (hostile forks & impersonation, maintainer/CI account takeover, malicious contributions, on-device stalkerware) following the Phase 6 cybersecurity hardening pass (`SECURITY.md`, commit-SHA-pinned CI actions, Dependabot, Gradle `distributionSha256Sum`, CODEOWNERS, import DoS guards). The production Ed25519 KB verifying key is now **pinned in-repo** as the build default (`AGENTS.md` Stop Gate #2 approval; see `docs/release-signing-and-obtainium.md` §3 for the tiered seed-storage policy and rotation plan).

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
| **TM-02** | **Compromised Mirror / Supply-Chain Tampering & Rollback** | Serving unsigned, bit-flipped, or older-version `.pack` snapshots (e.g., reverting *TMK Madde 40* legal updates) | Ed25519 signature verification over canonical manifest + SHA-256 digest of `.pack`; monotonic `pack_version` anti-rollback check against active pack metadata; atomic read-only SQLite swap; **production verifying key pinned in-repo** as the build default (`android/app/build.gradle.kts` `PRODUCTION_KB_VERIFYING_KEY_HEX`, Stop Gate #2-approved, format-guarded at Gradle configuration time and by a BuildConfig unit test) while CI tamper suites inject ephemeral test keys (`VerifierKeyConfig`); signing seed stored encrypted-at-rest (gpg AES-256) outside repo/CI with tmpfs-only plaintext ceremony windows (`docs/release-signing-and-obtainium.md` §3). | `sirkaf-kb` tamper suite enforces **100% rejection** of unsigned, bit-flipped, manifest-mismatched, or older `pack_version` packs; Gradle `require` + `UiLogicTest` guard the pin's format on every build. | Compromise of the signing seed requires an app update to rotate the pinned verifying key (Stop Gate #2). The seed is exposed only during signing ceremonies on the maintainer machine, so a *live persistent* compromise of that machine during a window could leak it — accepted for Alpha (no distribution) and eliminated by the planned Tier-2 clean-room regeneration before signed pack distribution goes live. |
| **TM-03** | **Offline Legacy Device Clock Skew** | Battery-drained Android 8/9 device resets RTC to `1970-01-01` (or earlier than `last_verified`), bypassing naive TTL expiration or triggering unsigned underflow | `sirkaf-safety::evaluate_ttl(today_utc, last_verified, review_cycle_days)` performs pure signed epoch-day arithmetic (`i64`) with zero clock syscalls; `today_utc < last_verified` returns `TtlStatus::ClockSkewSuspected` fail-closed (`is_eligible_for_rag() == false`), displays an amber clock-skew banner, and blocks AI RAG use. | `proptest` invariants prove `today < last_verified` always yields `ClockSkewSuspected` and excludes the record from RAG without panicking. | If an offline clock jumps *forward* falsely, entries conservatively appear expired (safe fail-closed direction: still viewable with amber staleness warning, excluded from RAG). |
| **TM-04** | **Casual Physical Inspection, Screenshots & Keyboard Learning** | Recents task-switcher thumbnails, accidental screenshots, or keyboard autocomplete learning sensitive queries | Activity-wide `WindowManager.LayoutParams.FLAG_SECURE` on all release screens (search, calculators, reading views); `IME_FLAG_NO_PERSONALIZED_LEARNING` on text/numeric input fields; zero on-disk history. | Release manifest/code audit + `uiautomator` / debug-hook visual QA (stripped in release builds). | The installed Sirkaf launcher icon and package ID (`org.sirkaf.app`) remain visible during physical inspection unless isolated inside Android Private Space or a Work Profile. Forensic memory extraction on an unlocked/rooted seized device is out of scope. |
| **TM-05** | **LLM Numeric/Unit Hallucination & Acute Crisis Misrouting** | Generative model invents dosages, swaps `pg/mL` vs. `pmol/L`, cites expired records, or delays emergency care | Deterministic `<150`-LOC query router runs pre-LLM acute red-flag screening first (zero network calls) alongside a persistent 1-tap Emergency & Crisis UI; stale/clock-skewed chunks excluded before ranking; composite BM25 + `>= 50%` term-coverage gate abstains locally on low confidence; fail-closed post-LLM `(value, unit)` + shared-unit range + locale-decimal + standalone-number + citation verifier falls back to verbatim KB passages. | 100% curated red-flag interception (0 network calls); 100% fail-closed blocking on mock-LLM ungrounded values/units/citations. | Pre-LLM keyword/pattern rules cannot exhaustively detect every phrasing of acute distress; therefore the persistent 1-tap Emergency/Crisis button remains permanently accessible independent of search or AI. |
| **TM-06** | **Memory Safety, Integer Overflow & Rust Supply-Chain Risk** | Unsafe memory bugs, arithmetic overflow in release builds, or vulnerable/incompatible crates | `#![forbid(unsafe_code)]` on `sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-kb-cli`; zero hand-written `unsafe` in `sirkaf-ffi`; workspace `[profile.release] overflow-checks = true`; `deny.toml` bans `serde_yaml`, `openssl*`, `aws-lc-*`, `tokio`, `hyper`, `sqlite-wasm-rs` and enforces GPL-3.0-compatible SPDX licenses; `cargo audit` + `proptest` + bounded fuzzing (`-runs=50000`). | `./scripts/verify.sh` and GitHub Actions CI run `clippy -D warnings`, `cargo deny check`, `cargo audit`, static `unsafe` checks, and dual-ABI NDK verification on every PR. | Bundled C SQLite3 (`rusqlite` `bundled`) and `ring` C/asm primitives remain inside the trusted computing base; tracked continuously via `cargo audit` and pinned `Cargo.lock`. |
| **TM-07** | **Hostile Fork, Impersonation & Fake Distribution Channels** | A malicious actor publishes a lookalike repo/app (e.g., `sirkaf-app`, `sirkaf-privacy`) or tricks Obtainium/F-Droid users into tracking a hostile fork that serves trojanized APKs or poisoned "knowledge packs" targeting transgender users | One canonical distribution identity: `github.com/okemal/sirkaf` with application ID `org.sirkaf.app`; release APKs signed offline (v1+v2+v3) with the air-gapped keystore and published with `SHA256SUMS.txt` (`docs/release-signing-and-obtainium.md`); the `offline` flavor's zero-permission manifest means a lookalike demanding extra permissions is detectable by users and reviewers; KB pack imports require the build-pinned Ed25519 verifying key, so a fork cannot feed signed packs to genuine installs; `SECURITY.md` documents the only official reporting/disclosure channel. | `aapt2` permission audit in CI; signed `SHA256SUMS.txt` published with every release; obtainium regex filters documented against the canonical repo. | Users who install from a *different* source than the documented canonical repo, or who grant a lookalike app excessive permissions, are outside what code can enforce; mitigated only by documentation and the visible zero-permission/consent posture of the genuine app. |
| **TM-08** | **Maintainer Account, Repository & CI Takeover** | Credential phishing or session theft against the maintainer's GitHub account; a compromised action/dependency executing in CI; malicious tags/releases pushed to impersonate official builds | CI hardening: all GitHub Actions pinned to **full commit SHAs** (never mutable tags), `persist-credentials: false` on every checkout, job-scoped `permissions: contents: read`, zero secrets stored in CI (release signing stays on the offline maintainer machine); `dependabot.yml` keeps cargo/gradle/action pins fresh; `deny.toml` `[sources]` denies unknown registries & git deps; Gradle wrapper pinned via `distributionSha256Sum`; `Cargo.lock` committed; AGENTS.md Stop Gates require human approval for pinned keys, new dependencies, permissions, and FFI changes; release tags require explicit human sign-off. | CI diff review on every PR (`ci.yml` is itself CODEOWNERS-protected path territory); `cargo deny check` / `cargo audit` gates; wrapper checksum verification on every CI Gradle run. | A full GitHub-account takeover could still push a malicious commit or tag; final defense is the air-gapped APK signing step — no CI credential can produce an installable official release — plus recommended GitHub settings (see §5). |
| **TM-09** | **Malicious Contribution & Dependency Social Engineering** | Hostile PRs disguising telemetry/exfiltration as "features", "crash fixes", or "analytics-free crash reporting"; typosquatted or backdoored crates; pressure to bypass AGENTS.md stop gates | Every PR requires human maintainer review (CODEOWNERS `* @okemal`, targeting branch-protection enforcement); CI's grep/aapt2/permission audits structurally reject added permissions, persistent-state APIs, and network code in the `offline` flavor regardless of PR wording; new crates outside the Section 3 allow-list and any manifest permission change are Stop Gate #3 items requiring explicit approval; Zero-PHI/zero-analytics is an invariant of the mission, not a preference; `SECURITY.md` asks for private disclosure of anything an outside contributor discovers. | `scripts/verify-android.sh` static greps for `SharedPreferences`/SQLite persistence and forbidden permissions; `deny.toml` wildcard & unknown-source bans; CODEOWNERS review. | A sufficiently persuasive socially-engineered *human approval* cannot be stopped by tooling; the mitigation is culture: AGENTS.md stop gates, the audit scorecard, and treating "just add analytics once" as a hard no. |
| **TM-10** | **On-Device Stalkerware & Intimate-Partner Surveillance** | Abusive partners or family with physical access install stalkerware, inspect installed apps, screen-record, or check backups/cloud sync to learn that someone uses Sirkaf | Offline flavor declares **zero permissions** (no INTERNET, no storage, no location — audited by `aapt2` in CI), giving stalkerware-scanning tools a minimal surface and users a verifiable "does nothing, phones nobody" posture; `FLAG_SECURE` blocks screenshots/recents thumbnails of queries and results; `allowBackup=false` + all-domain `data_extraction_rules` exclusions prevent cloud backups and device-transfer leaks; zero on-disk user state means there is nothing to sift through app data; launcher icon/package visibility in the app drawer is honestly documented with Android **Private Space**/Work Profile as the user-side mitigation; optional RAG runs only in the `standard` flavor behind an explicit per-session consent dialog. | CI manifest & data-extraction-rule audits; `FLAG_SECURE` code checks in `scripts/verify-android.sh`; Zero-PHI persistence greps. | An attacker with OS-level control (accessibility capture, rooted device, MDM) or who observes the screen directly is out of scope for app code; disclosed so users can choose Private Space, screen locks, and the `offline` flavor accordingly. |

---

## 3. Trust Boundaries Summary

1. **Pure Logic Boundary (`sirkaf-safety`):** Zero I/O, zero network, zero system clock, `#![forbid(unsafe_code)]`.
2. **Verified Storage Boundary (`sirkaf-kb`):** Read-only verified SQLite+FTS5 snapshot; pure-Rust locale normalization (`en`/`tr`/`kmr`/`ckb`/`ar`) avoids `unsafe` C FTS5 tokenizer registration.
3. **Optional Transport Boundary (`sirkaf-core` `rag-https`):** Compiled out entirely in `offline` builds; synchronous `ureq` + `rustls`(`ring`) behind explicit user opt-in and consent dialog in `standard` builds.
4. **Isolated FFI Boundary (`sirkaf-ffi`):** Thin Mozilla UniFFI macro glue (`jna@aar` + R8 rules + 16 KB `0x4000` ELF segment alignment on `arm64-v8a`), invoked strictly on Kotlin `Dispatchers.IO`.

---

## 4. Defense-in-Depth Import Guards (Phase 6)

Both layers fail closed before any unbounded read on legacy 2–3 GB RAM devices:

1. **Kotlin staging guard:** `copyUpTo(...)` (in `UiLogic.kt`) copies at most
   `MAX_PACK_IMPORT_BYTES` (64 MB) for a candidate `.pack` and
   `MAX_MANIFEST_IMPORT_BYTES` (64 KB) for its manifest, rejecting oversized
   selections with a localized error before native code runs.
2. **Rust native guard:** `sirkaf_core::import_verified_pack_files` re-checks
   both ceilings via filesystem metadata *before* `fs::read`/`read_to_string`,
   returning `OfflineError::InvalidArgument` (FFI: `InvalidInput`) — the
   authoritative backstop if a caller bypasses the Kotlin layer.

The 64 MB pack ceiling is deliberately generous versus the 15 MB seed-pack
budget so legitimate future packs are unaffected; regression tests use sparse
files (`import_rejects_oversized_candidates_before_reading_into_memory`,
`copyUpTo_enforcesBudgetAndFailsClosedOnOversizedSources`).

---

## 5. Recommended GitHub Settings (Human Actions, Stop Gate §4.2)

These cannot be committed as files and required the repository owner
(`@okemal`) to apply them in GitHub Settings — listed here so the intent is
auditable. **Status (verified via API, 2026-12-20): items 1–5 applied and
active** (branch + tag rulesets, Code-Owner review enforcement, private
vulnerability reporting, account 2FA); re-verify before relying on them:

1. **Branch protection on `main`:** require pull requests before merging,
   **require review from Code Owners** (enforces `.github/CODEOWNERS`),
   require status checks from both CI jobs (`Rust Workspace…`,
   `Android Offline MVP…`), require conversation resolution, and **forbid
   force pushes and deletions**.
2. **Ruleset / tag protection:** restrict creation of `v*` tags and releases
   to the maintainer so fake "releases" cannot be pushed from a compromised token.
3. **Private vulnerability reporting:** enable *GitHub Security Advisories*
   (already referenced by `SECURITY.md` and `CONTRIBUTING.md` §5).
4. **Account hardening:** passkey or hardware-key 2FA on `okemal`, and a
   recovery process that does not rely on SMS.
5. **Actions pinning policy:** keep all workflow actions pinned to full commit
   SHAs; Dependabot (`dependabot.yml`) opens the update PRs, which a human
   reviews and re-verifies against the upstream release notes.
6. **Secrets hygiene:** keep the repository secretless — release signing keys
   (Android keystore and Ed25519 KB signing seed) stay on the offline
   maintainer machine per `docs/release-signing-and-obtainium.md`.
