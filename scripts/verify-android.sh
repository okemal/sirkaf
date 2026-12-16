#!/usr/bin/env bash
# Sirkaf Phase 3+ Android offline MVP closed-loop verification harness.
# Verifies Zero-PHI/privacy static invariants, minSdk 26 UniFFI Java 8
# compatibility, JVM unit tests, dual-ABI split debug/release APKs,
# <= 15 MB APK & seed.pack budgets, zero merged manifest permissions via aapt2,
# 16 KB (0x4000) arm64-v8a ELF LOAD alignment (including libjnidispatch.so),
# deterministic seed.pack digest parity, and offline non-rag-https linking.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

SDK_ROOT="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$SDK_ROOT" && -f "android/local.properties" ]]; then
    SDK_ROOT="$(awk -F= '$1 == "sdk.dir" { print $2 }' android/local.properties | tr -d '\r')"
fi
if [[ -z "$SDK_ROOT" || ! -d "$SDK_ROOT" ]]; then
    echo "FAIL: ANDROID_HOME / ANDROID_SDK_ROOT not found (and android/local.properties has no valid sdk.dir)" >&2
    exit 1
fi
export ANDROID_HOME="$SDK_ROOT"
export ANDROID_SDK_ROOT="$SDK_ROOT"

if [[ -z "${ANDROID_NDK_HOME:-}" && -d "${SDK_ROOT}/ndk" ]]; then
    LATEST_NDK="$(ls -1d "${SDK_ROOT}/ndk"/* 2>/dev/null | sort -V | tail -n 1 || true)"
    if [[ -n "$LATEST_NDK" ]]; then
        export ANDROID_NDK_HOME="$LATEST_NDK"
    fi
fi
if [[ -z "${ANDROID_NDK_HOME:-}" || ! -d "${ANDROID_NDK_HOME}" ]]; then
    echo "FAIL: ANDROID_NDK_HOME not found under ${SDK_ROOT}/ndk" >&2
    exit 1
fi

echo "=== [1/6] Static Zero-PHI, privacy & minSdk 26 UniFFI assertions ==="
MANIFEST="android/app/src/main/AndroidManifest.xml"
NET_CFG="android/app/src/main/res/xml/network_security_config.xml"
MAIN_KT="android/app/src/main/java/org/sirkaf/app/MainActivity.kt"
PK_VIEW_KT="android/app/src/main/java/org/sirkaf/app/PkCurveView.kt"
LAYOUT_XML="android/app/src/main/res/layout/activity_main.xml"
UNIFFI_KT="android/app/src/main/java/uniffi/sirkaf/sirkaf.kt"

if sed 's/<!--.*-->//g' "$MANIFEST" | grep -qE 'uses-permission|android\.permission\.(INTERNET|ACCESS_NETWORK_STATE|ACCESS_WIFI_STATE|WRITE_EXTERNAL_STORAGE|READ_EXTERNAL_STORAGE)'; then
    echo "FAIL: forbidden network/storage permission found in $MANIFEST" >&2
    exit 1
fi
for required in \
    'android:allowBackup="false"' \
    'android:fullBackupContent="false"' \
    'android:usesCleartextTraffic="false"' \
    'android:supportsRtl="true"' \
    'android:label="@string/app_name"' \
    'android:networkSecurityConfig="@xml/network_security_config"'; do
    if ! grep -qF "$required" "$MANIFEST"; then
        echo "FAIL: missing $required in $MANIFEST" >&2
        exit 1
    fi
done
if ! grep -qF 'cleartextTrafficPermitted="false"' "$NET_CFG"; then
    echo "FAIL: missing cleartextTrafficPermitted=\"false\" in $NET_CFG" >&2
    exit 1
fi
if ! grep -q 'window\.setFlags(' "$MAIN_KT" || (( $(grep -c 'dialog\.window?\.setFlags(' "$MAIN_KT") < 2 )); then
    echo "FAIL: FLAG_SECURE must be applied to Activity window and all AlertDialog windows (Emergency + RAG consent) in $MAIN_KT" >&2
    exit 1
fi
STD_MANIFEST="android/app/src/standard/AndroidManifest.xml"
if sed 's/<!--.*-->//g' "$STD_MANIFEST" | grep -qE 'android\.permission\.(ACCESS_NETWORK_STATE|ACCESS_WIFI_STATE|WRITE_EXTERNAL_STORAGE|READ_EXTERNAL_STORAGE|ACCESS_FINE_LOCATION|ACCESS_COARSE_LOCATION)'; then
    echo "FAIL: forbidden extra permission found in $STD_MANIFEST" >&2
    exit 1
fi
if ! grep -q 'IME_FLAG_NO_PERSONALIZED_LEARNING' "$MAIN_KT"; then
    echo "FAIL: missing IME_FLAG_NO_PERSONALIZED_LEARNING in $MAIN_KT" >&2
    exit 1
fi
if ! grep -q 'isSaveEnabled = false' "$MAIN_KT"; then
    echo "FAIL: missing programmatic isSaveEnabled = false in $MAIN_KT" >&2
    exit 1
fi
if grep -rnE 'getSharedPreferences|SharedPreferences|SQLiteOpenHelper|openOrCreateDatabase|PreferenceManager' android/app/src/main/java/org/sirkaf/; then
    echo "FAIL: forbidden persistent user-state API detected in Kotlin sources" >&2
    exit 1
fi
if grep -qE 'override[[:space:]]+fun[[:space:]]+on(Save|Restore)InstanceState|import[[:space:]]+android\.os\.(Bundle|Parcelable)' "$PK_VIEW_KT"; then
    echo "FAIL: PkCurveView must not serialize PHI curve state across saved-instance Bundles" >&2
    exit 1
fi
INPUT_COUNT="$(grep -cE '<(EditText|CheckBox)\b' "$LAYOUT_XML")"
SAVE_DISABLED_COUNT="$(grep -cF 'android:saveEnabled="false"' "$LAYOUT_XML")"
if (( SAVE_DISABLED_COUNT < INPUT_COUNT )); then
    echo "FAIL: expected android:saveEnabled=\"false\" on all $INPUT_COUNT EditText/CheckBox inputs in $LAYOUT_XML (found $SAVE_DISABLED_COUNT)" >&2
    exit 1
fi
if grep -qE 'java\.lang\.ref\.Cleaner|Reference\.reachabilityFence' "$UNIFFI_KT"; then
    echo "FAIL: $UNIFFI_KT uses API 28+/33+ Cleaner/reachabilityFence; regenerate with java_8_compatible = true" >&2
    exit 1
fi
echo "OK: static Zero-PHI, FLAG_SECURE, IME, manifest, and minSdk 26 UniFFI invariants passed"

echo "=== [2/6] Android unit tests & offline + standard dual-ABI builds ==="
(
    cd android
    ./gradlew --no-daemon \
        testOfflineDebugUnitTest \
        testStandardDebugUnitTest \
        assembleOfflineDebug \
        assembleOfflineRelease \
        assembleStandardDebug \
        assembleStandardRelease
)

echo "=== [3/6] Footprint checks (split APKs <= 15 MB; seed.pack <= 15 MB) ==="
MAX_BYTES=15728640
REL_ARM64="android/app/build/outputs/apk/offline/release/app-offline-arm64-v8a-release-unsigned.apk"
REL_ARM32="android/app/build/outputs/apk/offline/release/app-offline-armeabi-v7a-release-unsigned.apk"
DBG_ARM64="android/app/build/outputs/apk/offline/debug/app-offline-arm64-v8a-debug.apk"
DBG_ARM32="android/app/build/outputs/apk/offline/debug/app-offline-armeabi-v7a-debug.apk"
STD_REL_ARM64="android/app/build/outputs/apk/standard/release/app-standard-arm64-v8a-release-unsigned.apk"
STD_REL_ARM32="android/app/build/outputs/apk/standard/release/app-standard-armeabi-v7a-release-unsigned.apk"
STD_DBG_ARM64="android/app/build/outputs/apk/standard/debug/app-standard-arm64-v8a-debug.apk"
STD_DBG_ARM32="android/app/build/outputs/apk/standard/debug/app-standard-armeabi-v7a-debug.apk"
SEED_PACK="android/app/build/generated/assets/seed.pack"

for artifact in \
    "$REL_ARM64" "$REL_ARM32" "$DBG_ARM64" "$DBG_ARM32" \
    "$STD_REL_ARM64" "$STD_REL_ARM32" "$STD_DBG_ARM64" "$STD_DBG_ARM32" \
    "$SEED_PACK"; do
    if [[ ! -f "$artifact" ]]; then
        echo "FAIL: expected build artifact missing: $artifact" >&2
        exit 1
    fi
    SIZE="$(wc -c < "$artifact")"
    if (( SIZE > MAX_BYTES )); then
        echo "FAIL: $artifact is $SIZE bytes (> $MAX_BYTES byte / 15 MB limit)" >&2
        exit 1
    fi
    printf 'OK: %-86s %9d bytes\n' "$artifact" "$SIZE"
done

echo "=== [4/6] Merged APK manifest permission & versionName audit (aapt2) ==="
AAPT2_BIN=""
if [[ -x "${SDK_ROOT}/build-tools/36.0.0/aapt2" ]]; then
    AAPT2_BIN="${SDK_ROOT}/build-tools/36.0.0/aapt2"
else
    AAPT2_BIN="$(ls -1 "${SDK_ROOT}"/build-tools/*/aapt2 2>/dev/null | sort -V | tail -n 1 || true)"
fi
if [[ -z "$AAPT2_BIN" || ! -x "$AAPT2_BIN" ]]; then
    echo "FAIL: aapt2 not found under ${SDK_ROOT}/build-tools" >&2
    exit 1
fi

SIRKAF_VERSION="$(tr -d '\r\n' < VERSION)"
for apk in "$REL_ARM64" "$REL_ARM32" "$DBG_ARM64" "$DBG_ARM32"; do
    PERMS="$("$AAPT2_BIN" dump permissions "$apk")"
    if printf '%s\n' "$PERMS" | grep -q 'uses-permission'; then
        echo "FAIL: unexpected permission(s) in merged manifest of offline APK $apk:" >&2
        printf '%s\n' "$PERMS" >&2
        exit 1
    fi
    BADGING="$("$AAPT2_BIN" dump badging "$apk" | awk 'NR == 1 { print }')"
    if ! printf '%s\n' "$BADGING" | grep -qF "versionName='$SIRKAF_VERSION'"; then
        echo "FAIL: $apk badging versionName does not match VERSION '$SIRKAF_VERSION': $BADGING" >&2
        exit 1
    fi
    echo "OK: zero uses-permission entries & versionName=$SIRKAF_VERSION in $apk"
done

for apk in "$STD_REL_ARM64" "$STD_REL_ARM32" "$STD_DBG_ARM64" "$STD_DBG_ARM32"; do
    PERM_LINES="$("$AAPT2_BIN" dump permissions "$apk" | grep 'uses-permission' || true)"
    EXPECTED_PERM="uses-permission: name='android.permission.INTERNET'"
    if [[ "$PERM_LINES" != "$EXPECTED_PERM" ]]; then
        echo "FAIL: standard APK $apk must declare ONLY android.permission.INTERNET; got:" >&2
        printf '%s\n' "$PERM_LINES" >&2
        exit 1
    fi
    BADGING="$("$AAPT2_BIN" dump badging "$apk" | awk 'NR == 1 { print }')"
    if ! printf '%s\n' "$BADGING" | grep -qF "versionName='$SIRKAF_VERSION'"; then
        echo "FAIL: $apk badging versionName does not match VERSION '$SIRKAF_VERSION': $BADGING" >&2
        exit 1
    fi
    echo "OK: INTERNET-only permission & versionName=$SIRKAF_VERSION in $apk"
done

echo "=== [5/6] 16 KB (0x4000) arm64-v8a ELF LOAD alignment & ABI packaging audit ==="
READELF_BIN=""
if command -v llvm-readelf >/dev/null 2>&1; then
    READELF_BIN="llvm-readelf"
elif command -v readelf >/dev/null 2>&1; then
    READELF_BIN="readelf"
else
    echo "FAIL: neither llvm-readelf nor readelf found on PATH" >&2
    exit 1
fi

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

unzip -q -o "$REL_ARM64" 'lib/arm64-v8a/*.so' 'assets/seed.pack' -d "$WORK_DIR/arm64"
unzip -q -o "$REL_ARM32" 'lib/armeabi-v7a/*.so' 'assets/seed.pack' -d "$WORK_DIR/arm32"
unzip -q -o "$STD_REL_ARM64" 'lib/arm64-v8a/*.so' 'assets/seed.pack' -d "$WORK_DIR/std_arm64"
unzip -q -o "$STD_REL_ARM32" 'lib/armeabi-v7a/*.so' 'assets/seed.pack' -d "$WORK_DIR/std_arm32"

for required_so in \
    "$WORK_DIR/arm64/lib/arm64-v8a/libsirkaf_ffi.so" \
    "$WORK_DIR/arm64/lib/arm64-v8a/libjnidispatch.so" \
    "$WORK_DIR/arm32/lib/armeabi-v7a/libsirkaf_ffi.so" \
    "$WORK_DIR/arm32/lib/armeabi-v7a/libjnidispatch.so" \
    "$WORK_DIR/std_arm64/lib/arm64-v8a/libsirkaf_ffi.so" \
    "$WORK_DIR/std_arm64/lib/arm64-v8a/libjnidispatch.so" \
    "$WORK_DIR/std_arm32/lib/armeabi-v7a/libsirkaf_ffi.so" \
    "$WORK_DIR/std_arm32/lib/armeabi-v7a/libjnidispatch.so"; do
    if [[ ! -f "$required_so" ]]; then
        echo "FAIL: expected native library missing from APK: $required_so" >&2
        exit 1
    fi
done

for so in "$WORK_DIR"/arm64/lib/arm64-v8a/*.so "$WORK_DIR"/std_arm64/lib/arm64-v8a/*.so; do
    LOAD_LINES="$("$READELF_BIN" -lW "$so" | awk '$1 == "LOAD" { print $NF }')"
    if [[ -z "$LOAD_LINES" ]]; then
        echo "FAIL: no ELF LOAD segments found in $so" >&2
        exit 1
    fi
    while IFS= read -r align_hex; do
        align_dec=$((align_hex))
        if (( align_dec < 16384 )); then
            echo "FAIL: $(basename "$so") LOAD alignment $align_hex ($align_dec) < 0x4000 (16384)" >&2
            exit 1
        fi
    done <<< "$LOAD_LINES"
    echo "OK: $(basename "$so") ($(basename "$(dirname "$(dirname "$so")")")) arm64-v8a LOAD segments aligned to >= 0x4000 (16 KB)"
done

if command -v strings >/dev/null 2>&1; then
    if strings "$WORK_DIR/arm64/lib/arm64-v8a/libsirkaf_ffi.so" | grep -qE 'ureq::|rustls::'; then
        echo "FAIL: offline libsirkaf_ffi.so appears to link ureq/rustls (rag-https must be excluded)" >&2
        exit 1
    fi
    echo "OK: offline libsirkaf_ffi.so excludes ureq/rustls (rag-https disabled)"
fi

echo "=== [6/6] Deterministic seed.pack digest parity check ==="
cargo run --quiet -p sirkaf-kb-cli -- build \
    --input kb \
    --output "$WORK_DIR/expected.pack" \
    --pack-version 1 \
    --created-utc 2026-12-16

EXPECTED_SHA="$(sha256sum "$WORK_DIR/expected.pack" | awk '{print $1}')"
ARM64_PACK_SHA="$(sha256sum "$WORK_DIR/arm64/assets/seed.pack" | awk '{print $1}')"
ARM32_PACK_SHA="$(sha256sum "$WORK_DIR/arm32/assets/seed.pack" | awk '{print $1}')"

if [[ "$EXPECTED_SHA" != "$ARM64_PACK_SHA" || "$EXPECTED_SHA" != "$ARM32_PACK_SHA" ]]; then
    echo "FAIL: APK seed.pack SHA-256 mismatch (expected=$EXPECTED_SHA arm64=$ARM64_PACK_SHA arm32=$ARM32_PACK_SHA)" >&2
    exit 1
fi
echo "OK: APK assets/seed.pack matches deterministic sha256=$EXPECTED_SHA"

echo "=== ALL SIRKAF ANDROID OFFLINE VERIFICATION GATES PASSED ==="
