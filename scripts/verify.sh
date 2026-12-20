#!/usr/bin/env bash
# Sirkaf Phase 1+ closed-loop verification harness.
# Runs static safety checks, formatting, unit/property tests, clippy,
# cargo-deny, cargo-audit, dual-ABI Android NDK checks/builds, and 16 KB ELF
# page-alignment verification on arm64-v8a.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "=== [1/8] Static #![forbid(unsafe_code)], FFI unsafe-free & SemVer parity check ==="
if [[ ! -f "VERSION" ]]; then
    echo "FAIL: missing root VERSION file" >&2
    exit 1
fi
if (( $(wc -l < VERSION) != 1 )); then
    echo "FAIL: VERSION must contain exactly one line" >&2
    exit 1
fi
SIRKAF_VERSION="$(tr -d '\r\n' < VERSION)"
if ! [[ "$SIRKAF_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[1-9][0-9]*)?$ ]]; then
    echo "FAIL: VERSION '$SIRKAF_VERSION' is not valid SemVer MAJOR.MINOR.PATCH[-(alpha|beta|rc).N]" >&2
    exit 1
fi
CARGO_VERSION="$(awk -F'"' '/^\[workspace\.package\]/{in_sec=1; next} /^\[/{in_sec=0} in_sec && /^version *=/{print $2; exit}' Cargo.toml)"
if [[ "$CARGO_VERSION" != "$SIRKAF_VERSION" ]]; then
    echo "FAIL: Cargo.toml [workspace.package] version ('$CARGO_VERSION') != VERSION ('$SIRKAF_VERSION')" >&2
    exit 1
fi
if [[ ! -f "CHANGELOG.md" ]] || ! grep -qF "## [Unreleased]" CHANGELOG.md || ! grep -qF "## [$SIRKAF_VERSION]" CHANGELOG.md; then
    echo "FAIL: CHANGELOG.md must contain both '## [Unreleased]' and '## [$SIRKAF_VERSION]'" >&2
    exit 1
fi
echo "OK: SemVer parity verified (VERSION == Cargo.toml == CHANGELOG.md == $SIRKAF_VERSION)"
for crate_entry in \
    "crates/sirkaf-safety/src/lib.rs" \
    "crates/sirkaf-kb/src/lib.rs" \
    "crates/sirkaf-core/src/lib.rs" \
    "crates/sirkaf-kb-cli/src/lib.rs" \
    "crates/sirkaf-kb-cli/src/main.rs"; do
    if ! grep -q '^#!\[forbid(unsafe_code)\]' "$crate_entry"; then
        echo "FAIL: missing #![forbid(unsafe_code)] in $crate_entry" >&2
        exit 1
    fi
done
if grep -rnE '\bunsafe\b' crates/sirkaf-ffi/src/; then
    echo "FAIL: hand-written unsafe keyword detected in crates/sirkaf-ffi/src/" >&2
    exit 1
fi
echo "OK: forbid(unsafe_code) verified on logic crates; zero hand-written unsafe in sirkaf-ffi"

echo "=== [2/8] Formatting check (cargo fmt) ==="
cargo fmt --all -- --check

echo "=== [3/8] Workspace, property & tamper tests (offline + --all-features) ==="
cargo test --workspace
cargo test --workspace --all-features
cargo test -p sirkaf-safety -- --nocapture
cargo test -p sirkaf-kb tamper -- --nocapture

echo "=== [4/8] Seed KB lint & byte-identical deterministic .pack reproducibility check ==="
cargo run --quiet -p sirkaf-kb-cli -- lint --input kb
REPRO_DIR="$(mktemp -d)"
trap 'rm -rf "$REPRO_DIR"' EXIT
cargo run --quiet -p sirkaf-kb-cli -- build \
    --input kb \
    --output "$REPRO_DIR/run1.pack" \
    --pack-version 2 \
    --created-utc 2026-12-20
cargo run --quiet -p sirkaf-kb-cli -- build \
    --input kb \
    --output "$REPRO_DIR/run2.pack" \
    --pack-version 2 \
    --created-utc 2026-12-20
SHA1="$(sha256sum "$REPRO_DIR/run1.pack" | awk '{print $1}')"
SHA2="$(sha256sum "$REPRO_DIR/run2.pack" | awk '{print $1}')"
if [[ "$SHA1" != "$SHA2" ]]; then
    echo "FAIL: non-deterministic .pack build ($SHA1 != $SHA2)" >&2
    exit 1
fi
PACK_BYTES="$(wc -c < "$REPRO_DIR/run1.pack")"
if (( PACK_BYTES > 15728640 )); then
    echo "FAIL: seed .pack size $PACK_BYTES bytes exceeds 15 MB ceiling" >&2
    exit 1
fi
echo "OK: deterministic seed .pack sha256=$SHA1 ($PACK_BYTES bytes <= 15 MB)"

echo "=== [5/8] Clippy lints (-D warnings, offline + --all-features) ==="
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings

echo "=== [6/8] Dependency license, ban & advisory checks (cargo deny) ==="
cargo deny check

echo "=== [7/8] RustSec vulnerability audit (cargo audit) ==="
cargo audit

echo "=== [8/8] Dual-ABI Android NDK check, rag-https build & 16 KB ELF alignment ==="
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
    if [[ -n "${ANDROID_HOME:-}" && -d "${ANDROID_HOME}/ndk" ]]; then
        LATEST_NDK="$(ls -1d "${ANDROID_HOME}/ndk"/* 2>/dev/null | sort -V | tail -n 1 || true)"
        if [[ -n "$LATEST_NDK" ]]; then
            export ANDROID_NDK_HOME="$LATEST_NDK"
        fi
    fi
fi

if [[ -z "${ANDROID_NDK_HOME:-}" || ! -d "${ANDROID_NDK_HOME}" ]]; then
    echo "FAIL: ANDROID_NDK_HOME not found (set ANDROID_NDK_HOME or ANDROID_HOME with ndk/ installed)" >&2
    exit 1
fi
echo "Using ANDROID_NDK_HOME=$ANDROID_NDK_HOME"

# Exact AGENTS.md Section 4.1 dual-ABI check (default offline feature set)
cargo ndk -t arm64-v8a -t armeabi-v7a check -p sirkaf-ffi

# Full dual-ABI link check including ring + rustls + ureq + bundled SQLite3 at minSdk 26
cargo ndk -t arm64-v8a -t armeabi-v7a --platform 26 build -p sirkaf-ffi --features rag-https

ARM64_SO="target/aarch64-linux-android/debug/libsirkaf_ffi.so"
if [[ ! -f "$ARM64_SO" ]]; then
    echo "FAIL: expected $ARM64_SO after cargo ndk build" >&2
    exit 1
fi

READELF_BIN=""
if command -v llvm-readelf >/dev/null 2>&1; then
    READELF_BIN="llvm-readelf"
elif command -v readelf >/dev/null 2>&1; then
    READELF_BIN="readelf"
else
    echo "FAIL: neither llvm-readelf nor readelf found on PATH" >&2
    exit 1
fi

echo "Verifying >= 16 KB (0x4000) ELF LOAD segment alignment on $ARM64_SO ($READELF_BIN)..."
LOAD_LINES="$("$READELF_BIN" -lW "$ARM64_SO" | awk '$1 == "LOAD" { print $NF }')"
if [[ -z "$LOAD_LINES" ]]; then
    echo "FAIL: no ELF LOAD segments found in $ARM64_SO" >&2
    exit 1
fi

while IFS= read -r align_hex; do
    align_dec=$((align_hex))
    if (( align_dec < 16384 )); then
        echo "FAIL: arm64-v8a LOAD segment alignment $align_hex ($align_dec) < 0x4000 (16384)" >&2
        exit 1
    fi
done <<< "$LOAD_LINES"
echo "OK: all arm64-v8a LOAD segments aligned to >= 0x4000 (16 KB)"

echo "=== ALL SIRKAF VERIFICATION GATES PASSED ==="
