# Reproducible Split APK Signing, GitHub Releases, F-Droid & Obtainium Guide

> **Stop Gates (`AGENTS.md` §4.2):** Never commit Android release keystores (`.jks`/`.p12`), Ed25519 private signing keys, or keystore passwords to this repository. Release tags (`vX.Y.Z`) require explicit human maintainer approval.

---

## 1. Reproducible Split APK Build (`offline` & `standard`)

From a clean checkout at the target release commit (pinned Rust toolchain via `rust-toolchain.toml`, locked Cargo dependencies via `Cargo.lock`, NDK r28+, JDK 21):

```bash
# 1. Verify SemVer parity, Rust workspace, supply-chain, adversarial suite & dual-ABI NDK
./scripts/verify.sh

# 2. Build & audit both offline (0 permissions) and standard (INTERNET only) split APKs
#    Optionally pass the release Ed25519 verifying key for signed KB pack imports:
#    -Psirkaf.kb.verifyingKeyHex=<64-hex-chars>
./scripts/verify-android.sh
```

Unsigned release split APKs are emitted at:
- `android/app/build/outputs/apk/offline/release/app-offline-arm64-v8a-release-unsigned.apk`
- `android/app/build/outputs/apk/offline/release/app-offline-armeabi-v7a-release-unsigned.apk`
- `android/app/build/outputs/apk/standard/release/app-standard-arm64-v8a-release-unsigned.apk`
- `android/app/build/outputs/apk/standard/release/app-standard-armeabi-v7a-release-unsigned.apk`

---

## 2. Signing & Generating `SHA256SUMS.txt` (Offline Maintainer Machine)

```bash
VERSION="$(tr -d '\r\n' < VERSION)"
APKSIGNER="${ANDROID_HOME}/build-tools/36.0.0/apksigner"
KEYSTORE="/path/to/offline/sirkaf-release.jks"
ALIAS="sirkaf-release"
OUT_DIR="dist/v${VERSION}"
mkdir -p "$OUT_DIR"

for flavor in offline standard; do
  for abi in arm64-v8a armeabi-v7a; do
    IN="android/app/build/outputs/apk/${flavor}/release/app-${flavor}-${abi}-release-unsigned.apk"
    OUT="${OUT_DIR}/sirkaf-${VERSION}-${flavor}-${abi}.apk"
    "$APKSIGNER" sign \
      --ks "$KEYSTORE" \
      --ks-key-alias "$ALIAS" \
      --v1-signing-enabled true \
      --v2-signing-enabled true \
      --v3-signing-enabled true \
      --out "$OUT" \
      "$IN"
    "$APKSIGNER" verify --verbose "$OUT"
  done
done

(cd "$OUT_DIR" && sha256sum sirkaf-*.apk > SHA256SUMS.txt)
```

---

## 3. Obtainium Import Configuration (GitHub Releases)

Users installing via [Obtainium](https://obtainium.imranr.dev/) can track Sirkaf directly from GitHub Releases without Google Play Services:

- **Air-Gapped `offline` Flavor (Recommended Default — 0 Permissions):**
  - App Source URL: `https://github.com/okemal/sirkaf`
  - Include Prereleases: `true` (for `0.1.0-alpha.*` releases)
  - Filter APKs by Regular Expression: `^sirkaf-.*-offline-arm64-v8a\.apk$` (or `armeabi-v7a` for 32-bit devices)
- **Opt-In `standard` Flavor (`INTERNET` Only — AI Disabled by Default):**
  - App Source URL: `https://github.com/okemal/sirkaf`
  - Include Prereleases: `true`
  - Filter APKs by Regular Expression: `^sirkaf-.*-standard-arm64-v8a\.apk$`

---

## 4. F-Droid Metadata & Inclusion Notes

- Store metadata lives under [`fastlane/metadata/android/en-US/`](../fastlane/metadata/android/en-US/) (`title.txt`, `short_description.txt`, `full_description.txt`).
- F-Droid's official build recipe should target the **`offline` flavor** (`./gradlew assembleOfflineRelease`), which declares zero permissions, links zero proprietary SDKs, and compiles `sirkaf-ffi` strictly from `Cargo.lock` without `rag-https`.
