# Phase 3 — Offline Android MVP QA & Verification Record

> **Scope:** Automated headless verification record, architecture rationale, security/privacy boundary evidence, and human physical-device sign-off checklist for **Phase 3 (Slices 3A, 3B, 3C)** on branch `feat/phase3-offline-android-mvp`.

---

## 1. Architecture & Boundary Decisions

- **UI Toolkit (Classic Android XML Views vs. Jetpack Compose):** Per `PLAN.md` §2, the Phase 3 offline Android client (`android/app/`) uses classic Android XML Views (`Activity`, `ScrollView`, custom `PkCurveView` Canvas plot) with **only two runtime dependencies** (`net.java.dev.jna:jna:5.19.1@aar` and `org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0`). This avoids Compose runtime, Material, and third-party charting overhead, keeping R8-minified release split APKs at **3.06 MB (`arm64-v8a`) / 2.79 MB (`armeabi-v7a`)** — roughly 5x below the 15 MB ceiling — and keeping the view tree minimal (`84` Views, `0` WebViews).
- **Zero-Cloud Offline Flavor & Zero Permissions:** The `offline` product flavor links `sirkaf-ffi` **without** the `rag-https` Cargo feature (`ureq`/`rustls` absent from `libsirkaf_ffi.so`), declares zero `uses-permission` entries in `AndroidManifest.xml`, sets `allowBackup="false"`, `fullBackupContent="false"`, `usesCleartextTraffic="false"`, and ships `network_security_config.xml` (`cleartextTrafficPermitted="false"`).
- **Seed Pack vs. Signed Import Trust Model (Stop Gate #2 Compliance):**
  - **Bundled `assets/seed.pack`:** Compiled deterministically at build time by `sirkaf-kb-cli build --input kb --pack-version 2 --created-utc 2026-12-20` (Phase 6B expansion; Phase 3 shipped `pack-version 1` / `2026-12-16` / 9 documents) and protected by the Android APK signature. The *private* Ed25519 signing seed is never committed; the production **public** verifying key is pinned in-repo as the build default (PR #17).
  - **User-Imported `.pack` + `.manifest.json`:** Verified via `importVerifiedPack` (Ed25519 signature + SHA-256 digest + monotonic `pack_version` anti-rollback + atomic staging swap) against `BuildConfig.SIRKAF_KB_VERIFYING_KEY_HEX`, whose default is the **in-repo pinned production key** (`PRODUCTION_KB_VERIFYING_KEY_HEX` in `android/app/build.gradle.kts`, format-guarded at configuration time and by a `UiLogicTest` BuildConfig check). The `sirkaf.kb.verifyingKeyHex` gradle property remains a mechanical hook only; key changes go through Stop Gate #2 review (`docs/release-signing-and-obtainium.md` §3).
- **Build-Time UniFFI Codegen (`cli` feature):** `crates/sirkaf-ffi` keeps `uniffi/cli` behind an optional `cli` Cargo feature used solely to invoke `uniffi-bindgen` on the host during Kotlin binding regeneration (`crates/sirkaf-ffi/uniffi.toml` sets `java_8_compatible = true` for `minSdk 26`). Transitive `askama_derive -> basic-toml 0.1.10` (`RUSTSEC-2026-0374`, unmaintained warning) is strictly build-time codegen and is **never** linked into `libsirkaf_ffi.so`.

---

## 2. Automated Verification Gate Results

### 2.1 Rust Workspace, Supply-Chain & Dual-ABI NDK (`./scripts/verify.sh`)

- `[1/8]` `#![forbid(unsafe_code)]` verified across `sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-kb-cli`; zero hand-written `unsafe` in `sirkaf-ffi`.
- `[2/8]` `cargo fmt --all -- --check`: PASS.
- `[3/8]` `cargo test --workspace` + `--all-features` + `sirkaf-safety` property tests + `sirkaf-kb` tamper/rollback suite: PASS.
- `[4/8]` Deterministic `.pack` reproducibility: byte-identical `seed.pack` (`122,880` bytes, `sha256=50f6e9de92787dcc2aa696094203fe54816559293a851175b58a40a3048e0df2`).
- `[5/8]` `cargo clippy --workspace --all-targets -- -D warnings` (offline + `--all-features`): PASS.
- `[6/8]` `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
- `[7/8]` `cargo audit`: 0 vulnerabilities (1 allowed unmaintained warning on build-only `basic-toml 0.1.10`).
- `[8/8]` Dual-ABI `cargo ndk -t arm64-v8a -t armeabi-v7a` check + `--platform 26 build --features rag-https` + 16 KB (`0x4000`) `arm64-v8a` ELF `LOAD` alignment: PASS.

### 2.2 Android Offline Verification Harness (`./scripts/verify-android.sh`)

| Gate | Measured Result | Threshold / Requirement | Status |
| :--- | :--- | :--- | :---: |
| Static Zero-PHI & Privacy Audit | `FLAG_SECURE` on Activity & `AlertDialog`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, `saveEnabled="false"` on all 7 inputs, zero `SharedPreferences`/SQLite/Bundle PHI state, zero API 28+/33+ UniFFI `Cleaner`/`reachabilityFence` | All mandatory invariants | **PASS** |
| JVM Unit Tests | `testOfflineDebugUnitTest` (`UiLogicTest`) | All green | **PASS** |
| Release `arm64-v8a` Split APK | `3,055,795` bytes (`2.91 MiB`) | `<= 15,728,640` bytes (`15 MiB`) | **PASS** |
| Release `armeabi-v7a` Split APK | `2,789,767` bytes (`2.66 MiB`) | `<= 15,728,640` bytes (`15 MiB`) | **PASS** |
| Debug `arm64-v8a` / `armeabi-v7a` APKs | `5,295,451` / `5,029,423` bytes | `<= 15,728,640` bytes | **PASS** |
| Bundled `assets/seed.pack` | `122,880` bytes (`120 KiB`), matches deterministic SHA-256 | `<= 15,728,640` bytes + digest parity | **PASS** |
| `aapt2 dump permissions` (all 4 APKs) | `0` `uses-permission` entries | `0` permissions in `offline` flavor | **PASS** |
| `arm64-v8a` 16 KB ELF `LOAD` Alignment | Both `libsirkaf_ffi.so` and `libjnidispatch.so` `0x4000` | `>= 0x4000` (16 KB page alignment) | **PASS** |
| Offline Native Library Link Check | Zero `ureq::` / `rustls::` symbols in `libsirkaf_ffi.so` | `rag-https` excluded from `offline` | **PASS** |

---

## 3. Automated Headless Emulator QA Results

**Environment:** Local AVD `Medium_Phone_API_37.0` (`x86_64,arm64-v8a` via `ndk_translation`, Android API 37, `-memory 2048 -no-window -no-audio -no-boot-anim -gpu swiftshader_indirect -tcpdump /tmp/sirkaf_offline.pcap`) running `app-offline-arm64-v8a-debug.apk`.

> **API-Level & ARM-Translation Caveat:** An Android 8/9 (API 26/27) system image was not installed on the development host during this run, so live headless verification ran on API 37 with `arm64-v8a` ARM binary translation. Compile-time API 26 compatibility is enforced via `minSdk = 26`, `cargo ndk --platform 26`, and `uniffi.toml` `java_8_compatible = true`; final legacy-OS latency/RAM sign-off remains gated on physical Android 8/9 hardware (§5).

| Headless QA Check | Observed Result | Status |
| :--- | :--- | :---: |
| Cold launch & JNI/JNA loading | `Displayed org.sirkaf.app/.MainActivity: +706ms`; `libjnidispatch.so` + `libsirkaf_ffi.so` loaded cleanly; zero `AndroidRuntime` errors | **PASS** |
| Offline FTS5 Search (`TMK madde 40`) | Returned `5` verified results; top hit `Türk Medeni Kanunu Madde 40 — Cinsiyet Değişikliği İzni ve AYM 2018 İptal Kararı` with tier/content-mode/language/jurisdiction/license/TTL metadata | **PASS** |
| Lab Converter (`100 pg/mL` E2 -> `pmol/L`) | `100.0000 pg/mL = 367.1234 pmol/L` (exact IUPAC 2021) | **PASS** |
| 3-Compartment PK Simulator (`5 mg / 7 d` EV IM) | `Cycle mean concentration: 311.570 pg/mL`, `Evidence quality: Moderate`, `0.60x to 1.65x`, custom `PkCurveView` shaded band + TalkBack numeric table rendered | **PASS** |
| Bundled Seed Pack Metadata | `Bundled seed pack (trusted inside the APK signature)`, `Pack version: 1 • Schema: 1 • Created: 2026-12-16 • Documents: 9` *(Phase 3 record; superseded in Phase 6B by pack v2, created 2026-12-20, 16 documents)* | **PASS** |
| `FLAG_SECURE` (Activity + Emergency `AlertDialog`) | Both `MainActivity` and Emergency `AlertDialog` windows carry `fl=... SECURE ...`; `adb screencap` renders a black window without debug hook | **PASS** |
| Keyboard Privacy (`IME_FLAG_NO_PERSONALIZED_LEARNING`) | `GoogleInputMethodService.onStartInput()` confirmed `enableLearning=false` | **PASS** |
| Zero Outbound Traffic (PCAP + UID `10236`) | `-tcpdump` PCAP: `24` bytes (`0` packets captured); `/proc/net/{tcp,tcp6,udp,udp6}`: `0` sockets for UID `10236`; `dumpsys netstats`: `0` bytes | **PASS** |
| TalkBack Hierarchy + Visual QA (`en` Light, `ar` RTL Dark) | `uiautomator dump` verified semantic labels and emergency `contentDescription`; debug-only visual inspection confirmed clean edge-to-edge insets, full Arabic RTL mirroring, and dark-mode contrast | **PASS** |
| Idle RAM (`dumpsys meminfo`, debug APK under `ndk_translation`) | `TOTAL PSS: 67,808 KB` (`Java Heap 9.1 MB`, `Native Heap 14.1 MB`, `Code 7.8 MB`, `Memfd 12.9 MB` from `ndk_translation` JIT + `4.2 MB` unminified debug DEX) | **NOTE** (re-verify R8 release build natively on physical Android 8/9 hardware in §5) |

---

## 4. Physical Hardware Verification (Android 16 / API 36, `arm64-v8a`)

**Device:** Personal `arm64-v8a` Android 16 (`API 36`) handset (`MemTotal: 7,556,364 KB`), tested with locally signed R8-minified `app-offline-arm64-v8a-release-unsigned.apk` (plus debug build comparison).

| Physical-Device Check | Observed Result | Status |
| :--- | :--- | :---: |
| Cold launch (`am start -W`, R8 release) | `LaunchState: COLD`, `TotalTime: 445 ms` (`84` Views, `0` WebViews) | **PASS** |
| Requested permissions (`dumpsys package`) | `0` requested permissions | **PASS** |
| `FLAG_SECURE` hardware screenshot block | Hardware screenshot blocked by OS security policy | **PASS** |
| Release idle memory (`dumpsys meminfo`) | **Non-graphics PSS: `28.8 MB`** (`Java Heap: 2.0 MB`, `Native Heap: 13.2 MB`, `Code: 2.3 MB`, `Stack: 0.7 MB`, `Private Other: 1.9 MB`, `System: 8.7 MB`). OS/GPU `Graphics` (`EGL mtrack: 56.0 MB`, `Gfx/GL: 2.9 MB`) brings `TOTAL PSS` to `86.4 MB` (`88,479 KB`) on this 8 GB high-DPI Android 16 device (vs. `117.3 MB` in unminified debug). | **PASS** (legacy 2–3 GB Android 8/9 check remains in §5) |

### Follow-Up UI/UX Polish Backlog (Observed During Physical-Device Review)

1. **Markdown Rendering in KB Search Hits:** Search result bodies currently render raw Markdown syntax verbatim in plain `TextView`s. Planned follow-up: render headings, bold/italic emphasis, bullet lists, and inline citations cleanly via lightweight Android `SpannableStringBuilder` (zero `WebView` or heavy Markdown library bloat).
2. **Calculator Output Scannability:** Calculator outputs (especially the full PK time-series text table under `PkCurveView` and multi-line ester details) currently have visual verbosity/bloat. Planned follow-up: present compact summary metrics up front with an expandable/collapsible full numeric table so the screen stays concise while remaining 100% TalkBack-accessible.

---

## 5. Remaining Legacy Physical-Device Sign-Off Gate (Android 8/9, 2–3 GB RAM)

Per `AGENTS.md` §4.1 and `PLAN.md` §3, complete the remaining legacy-hardware checks on a physical **2–3 GB RAM Android 8/9 (`API 26–28`, `arm64-v8a` or `armeabi-v7a`)** device with a signed release split APK before milestone release sign-off:

- [x] Verify zero permissions granted/requested and hardware `FLAG_SECURE` screenshot blocking on physical `arm64-v8a` hardware (Android 16 / API 36).
- [ ] Confirm offline cold launch and measure P95 FTS5 query latency across `en`, `tr`, `kmr`, and `ar` queries (`<= 50 ms`) on physical Android 8/9 hardware.
- [ ] Measure idle release RAM via `adb shell dumpsys meminfo org.sirkaf.app` (`TOTAL PSS <= 60 MB`) on physical 2–3 GB RAM Android 8/9 hardware.
- [ ] Verify TalkBack screen-reader traversal, persistent one-tap Emergency/Crisis button reachability, and Arabic RTL + Dark Mode legibility on physical hardware.
- [ ] Verify signed `.pack` + `.manifest.json` import succeeds with an approved release key and rejects tampered/rollback packs without disrupting the active KB.
