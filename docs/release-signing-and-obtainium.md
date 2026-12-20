# Reproducible Split APK Signing, GitHub Releases, F-Droid & Obtainium Guide

> **Stop Gates (`AGENTS.md` §4.2):** Never commit Android release keystores (`.jks`/`.p12`), Ed25519 private signing keys, or keystore passwords to this repository. Release tags (`vX.Y.Z`) require explicit human maintainer approval.

---

## 1. Reproducible Split APK Build (`offline` & `standard`)

From a clean checkout at the target release commit (pinned Rust toolchain via `rust-toolchain.toml`, locked Cargo dependencies via `Cargo.lock`, NDK r28+, JDK 21):

```bash
# 1. Verify SemVer parity, Rust workspace, supply-chain, adversarial suite & dual-ABI NDK
./scripts/verify.sh

# 2. Build & audit both offline (0 permissions) and standard (INTERNET only) split APKs
#    The production Ed25519 verifying key is PINNED in-repo as the build
#    default (android/app/build.gradle.kts PRODUCTION_KB_VERIFYING_KEY_HEX),
#    so no flag is needed; see section 3 for the key's policy and rotation.
./scripts/verify-android.sh
```

Unsigned release split APKs are emitted at:
- `android/app/build/outputs/apk/offline/release/app-offline-arm64-v8a-release-unsigned.apk`
- `android/app/build/outputs/apk/offline/release/app-offline-armeabi-v7a-release-unsigned.apk`
- `android/app/build/outputs/apk/standard/release/app-standard-arm64-v8a-release-unsigned.apk`
- `android/app/build/outputs/apk/standard/release/app-standard-armeabi-v7a-release-unsigned.apk`

---

## 2. Signing & Generating `SHA256SUMS.txt` (Offline Maintainer Machine)

### Release signing certificate (public — safe to read/commit)

- **Keystore file (NEVER commit):** `$HOME/.local/share/sirkaf-keys/sirkaf-release.p12` (PKCS12 format, passphrase-protected — note: a `.p12`, not a `.jks`)
- **Signer certificate DN:** `CN=Onat Kemal Gede, OU=Android Release, O=Sirkaf, C=TR`
- **Signer certificate SHA-256:** `539217f0af86d1962b3219e83f27bd6c0d396f38e6e6df7579888686999eb1fa`

**User-side provenance check (defends TM-07 fake-distribution attacks):** anyone can verify that an APK really came from this project's keystore:

```bash
apksigner verify --print-certs sirkaf-<VERSION>-<flavor>-<abi>.apk
# "Signer #1 certificate SHA-256 digest" must equal 539217f0…b1fa above.
```

**Custody policy (stricter than the Ed25519 KB key):** the Android release
keystore **can never be regenerated** — losing it permanently breaks the
update path for every installed user (forced uninstall/reinstall). Therefore:
keep an offline removable-media backup of the `.p12` (the file is itself an
encrypted container, so a plain copy is acceptable), and store the
keystore/key passphrases **separately** from the backup (password manager or
paper) — never in the same directory, and never in this repository.

### Signing ceremony

```bash
VERSION="$(tr -d '\r\n' < VERSION)"
APKSIGNER="${ANDROID_HOME}/build-tools/36.0.0/apksigner"
KEYSTORE="$HOME/.local/share/sirkaf-keys/sirkaf-release.p12"
# Confirm the alias (entry name) before first use:
#   keytool -list -keystore "$KEYSTORE" -storetype PKCS12
ALIAS="sirkaf-release"
OUT_DIR="dist/v${VERSION}"
mkdir -p "$OUT_DIR"

for flavor in offline standard; do
  for abi in arm64-v8a armeabi-v7a; do
    IN="android/app/build/outputs/apk/${flavor}/release/app-${flavor}-${abi}-release-unsigned.apk"
    OUT="${OUT_DIR}/sirkaf-${VERSION}-${flavor}-${abi}.apk"
    # v1 (JAR) signing is unnecessary at minSdk 26 and disabled, matching the
    # published v0.1.0-alpha.1 APKs; v2 + v3 cover Android 7.0+ installs.
    "$APKSIGNER" sign \
      --ks "$KEYSTORE" \
      --ks-key-alias "$ALIAS" \
      --v1-signing-enabled false \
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

## 3. KB Pack Signing Key (Ed25519): Pinning, Storage & Rotation

### Pinned production verifying key (public — safe to read/commit)

- **Verifying key (hex):** `1f5def318779737fa3f72bb2089d0598b6d472c393b6c334a29e5b10187f57cc`
- **Fingerprint (SHA-256 of the raw 32 key bytes):** `11b041a6ae4e546cc20547473cc5d6dc04aa1cd825af623d14ce5a8aa12455f0`
- Pinned as the default of `sirkaf.kb.verifyingKeyHex` in
  `android/app/build.gradle.kts`; a Gradle configuration-time `require` plus a
  `UiLogicTest` BuildConfig unit test guarantee the pin is always exactly
  64 lowercase hex characters, so a typo cannot ship.
- **Rotation is `AGENTS.md` §4.2 Stop Gate #2:** explicit human-approved PR
  **plus an app update** (installed APKs keep verifying against the key they
  shipped with). The `-Psirkaf.kb.verifyingKeyHex` property remains a
  mechanical hook only; policy is that key changes land in the build script
  through review.

### Signing-seed storage policy (tiered & honest)

The **signing seed** (private; 32 random bytes as 64 hex chars) is the secret
that must never enter this repository, CI, or any agent/chat session. Sirkaf
uses a documented tiered policy instead of pretending an air gap exists:

1. **At rest (Tier 1, current — Alpha):** the seed exists ONLY as a
   `gpg`-symmetric-encrypted file (AES-256, SHA-512 S2K) stored outside the
   repo (dedicated directory / removable media), with a second encrypted copy
   as backup. Only the passphrase holder can decrypt it; disk theft or repo
   compromise yields only ciphertext.
2. **During signing ceremonies:** the plaintext seed exists ONLY in tmpfs
   (`/dev/shm`) on the maintainer machine, in a no-history shell with core
   dumps disabled, and is `shred`-ed immediately after use. This machine's
   swap is zram (compressed RAM), so swapped-out pages never reach physical
   disk. Ceremony commands are in `AGENTS.md` §5 conventions and below.
3. **Before signed pack distribution goes live (Tier 2, planned —
   Beta/F-Droid/Obtainium packs):** regenerate the keypair in a clean room
   (never-networked live-USB session or borrowed offline laptop) and rotate
   the pinned verifying key via a Stop-Gate #2 PR as part of that release.
   Rotation is free while no user installs exist.

**Honest residual risk:** a *live, persistent* compromise of the maintainer
machine during a ceremony window could capture the plaintext seed or
passphrase. This is accepted for Alpha (no distribution, no users) and is
eliminated by the Tier 2 rotation before the key protects real users.

### Signing ceremony (maintainer machine, typed by the maintainer only)

```bash
HISTFILE=/dev/null bash
ulimit -c 0
umask 077
cd /dev/shm

# Decrypt the seed from persistent encrypted storage into RAM only:
gpg --decrypt ~/.local/share/sirkaf-keys/sirkaf-kb-signing-seed.hex.gpg > seed.hex

# Compile + sign the pack (prints the verifying pubkey; cross-check it!):
cargo run --release -p sirkaf-kb-cli -- build \
    --input kb \
    --output sirkaf-<VERSION>-kb.pack \
    --pack-version <N> \
    --created-utc <YYYY-MM-DD> \
    --sign-key-hex-file /dev/shm/seed.hex \
    --manifest-out sirkaf-<VERSION>-kb.manifest.json

# Verify the round-trip before publishing:
cargo run --release -p sirkaf-kb-cli -- verify \
    --pack sirkaf-<VERSION>-kb.pack \
    --manifest sirkaf-<VERSION>-kb.manifest.json \
    --pubkey-hex 1f5def318779737fa3f72bb2089d0598b6d472c393b6c334a29e5b10187f57cc

# Copy the signed pack + manifest to their distribution location, then:
shred -u /dev/shm/seed.hex
exit
```

---

## 4. Obtainium Import Configuration (GitHub Releases)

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

## 5. F-Droid Metadata & Inclusion Notes

- Store metadata lives under [`fastlane/metadata/android/en-US/`](../fastlane/metadata/android/en-US/) (`title.txt`, `short_description.txt`, `full_description.txt`).
- F-Droid's official build recipe should target the **`offline` flavor** (`./gradlew assembleOfflineRelease`), which declares zero permissions, links zero proprietary SDKs, and compiles `sirkaf-ffi` strictly from `Cargo.lock` without `rag-https`.
