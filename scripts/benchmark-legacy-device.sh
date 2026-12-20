#!/usr/bin/env bash
# Sirkaf legacy-device benchmark & sign-off harness (Phase 6B workstream 4).
#
# Runs the debug-build-only FTS5 search benchmark (logcat tag
# `SirkafBenchmark`) plus an idle-RAM measurement against ANY adb target:
# an emulated Android 8/9 AVD today, or physical 2–3 GB hardware later —
# the same command, the same report.
#
# Usage:
#   ./scripts/benchmark-legacy-device.sh [-s SERIAL] [-n RUNS] [--skip-install] [--pcap FILE]
#
#   -s SERIAL      adb serial (default: $ANDROID_SERIAL or the single
#                  connected target; fails if several are connected)
#   -n RUNS        benchmark iterations per query (default 20, max 200)
#   --skip-install assume the current offline debug APK is already installed
#   --pcap FILE    optional: summarize a host-side pcap captured by booting
#                  the emulator with `-tcpdump FILE` (see the runbook at
#                  docs/legacy-benchmark.md for the full PCAP audit).
#
# HONEST CAVEATS (printed with the report):
#   * The benchmark hook exists only in DEBUG builds, which carry debug-build
#     overhead: latency numbers are a conservative UPPER bound and idle RAM
#     includes debug overhead. The authoritative ≤50 ms P95 / ≤60 MB gates
#     stay on RELEASE builds on physical hardware (human sign-off).
#   * On emulators, latency is additionally non-representative (CPU
#     translation/emulation). Emulator runs are engineering smoke evidence;
#     they do not close the scorecard's physical-device gate.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

RUNS=20
SERIAL_ARG=()
SKIP_INSTALL=0
PCAP_FILE=""
while (( $# > 0 )); do
    case "$1" in
        -s) SERIAL_ARG=(-s "$2"); shift 2 ;;
        -n) RUNS="$2"; shift 2 ;;
        --skip-install) SKIP_INSTALL=1; shift ;;
        --pcap) PCAP_FILE="$2"; shift 2 ;;
        *) echo "unknown option: $1 (see header comment)" >&2; exit 1 ;;
    esac
done
if (( RUNS < 1 || RUNS > 200 )); then
    echo "FAIL: -n RUNS must be in 1..200" >&2
    exit 1
fi

SDK_ROOT="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$SDK_ROOT" && -f "android/local.properties" ]]; then
    SDK_ROOT="$(awk -F= '$1 == "sdk.dir" { print $2 }' android/local.properties | tr -d '\r')"
fi
if [[ -z "$SDK_ROOT" || ! -d "$SDK_ROOT" ]]; then
    echo "FAIL: ANDROID_HOME / ANDROID_SDK_ROOT not found (and android/local.properties has no valid sdk.dir)" >&2
    exit 1
fi
ADB="$SDK_ROOT/platform-tools/adb"

echo "=== [1/6] Resolving adb target ==="
if (( ${#SERIAL_ARG[@]} == 0 )); then
    mapfile -t CONNECTED < <("$ADB" devices | awk 'NR > 1 && $2 == "device" { print $1 }')
    if (( ${#CONNECTED[@]} == 0 )); then
        echo "FAIL: no adb target in 'device' state. Connect an emulator/device or pass -s SERIAL." >&2
        exit 1
    elif (( ${#CONNECTED[@]} > 1 )); then
        echo "FAIL: multiple targets connected (${CONNECTED[*]}); pass -s SERIAL." >&2
        exit 1
    fi
    SERIAL_ARG=(-s "${CONNECTED[0]}")
fi
ADB_T=("${ADB}" "${SERIAL_ARG[@]}")
SERIAL="${SERIAL_ARG[1]}"
API_LEVEL="$("${ADB_T[@]}" shell getprop ro.build.version.sdk | tr -d '\r')"
ABI="$("${ADB_T[@]}" shell getprop ro.product.cpu.abi | tr -d '\r')"
MODEL="$("${ADB_T[@]}" shell getprop ro.product.model | tr -d '\r')"
EMULATED="no"
if "${ADB_T[@]}" shell getprop ro.build.characteristics | tr -d '\r' | grep -q emulator ||
   [[ "$SERIAL" == emulator-* ]]; then
    EMULATED="yes"
fi
echo "OK: target $SERIAL (model=$MODEL api=$API_LEVEL abi=$ABI emulated=$EMULATED)"
if [[ "$API_LEVEL" != 26 && "$API_LEVEL" != 27 && "$EMULATED" == "no" ]]; then
    echo "WARN: physical target is not Android 8/9 (API 26/27); the scorecard gate expects legacy hardware." >&2
fi

echo "=== [2/6] Building & installing offline debug APK (benchmark hook) ==="
APK=""
if (( SKIP_INSTALL == 0 )); then
    (cd android && ./gradlew --no-daemon assembleOfflineDebug) >/dev/null
fi
case "$ABI" in
    arm64-v8a) APK="android/app/build/outputs/apk/offline/debug/app-offline-arm64-v8a-debug.apk" ;;
    armeabi-v7a|armeabi) APK="android/app/build/outputs/apk/offline/debug/app-offline-armeabi-v7a-debug.apk" ;;
    *)
        # x86/x86_64 emulator images translate ARM code; older (API 26/27)
        # images translate 32-bit only, so prefer armeabi-v7a there.
        if (( API_LEVEL < 28 )); then
            APK="android/app/build/outputs/apk/offline/debug/app-offline-armeabi-v7a-debug.apk"
        else
            APK="android/app/build/outputs/apk/offline/debug/app-offline-arm64-v8a-debug.apk"
        fi
        echo "NOTE: target ABI is $ABI; installing ARM APK ($APK) via image translation — latency is reference-only." >&2
        ;;
esac
if [[ ! -f "$APK" ]]; then
    echo "FAIL: expected APK missing: $APK (build it without --skip-install)" >&2
    exit 1
fi
"${ADB_T[@]}" install -r "$APK" >/dev/null
echo "OK: installed $(basename "$APK")"

echo "=== [3/6] Idle RAM after plain launch (debug build, includes debug overhead) ==="
"${ADB_T[@]}" shell am force-stop org.sirkaf.app >/dev/null 2>&1 || true
"${ADB_T[@]}" shell am start -n org.sirkaf.app/.MainActivity >/dev/null
sleep 12
MEMINFO="$("${ADB_T[@]}" shell dumpsys meminfo org.sirkaf.app)"
IDLE_PSS_KB="$(printf '%s\n' "$MEMINFO" | awk '
    /TOTAL PSS:/ { for (i = 1; i <= NF; i++) if ($i ~ /^[0-9]+$/) { print $i; exit } }
    /^ *TOTAL / { print $2; exit }
')"
if [[ -z "$IDLE_PSS_KB" ]]; then
    echo "FAIL: could not parse TOTAL PSS from dumpsys meminfo output:" >&2
    printf '%s\n' "$MEMINFO" | awk 'NR <= 6 { print }' >&2
    exit 1
fi
IDLE_MB="$(awk -v kb="$IDLE_PSS_KB" 'BEGIN { printf "%.1f", kb / 1024.0 }')"
echo "OK: idle TOTAL PSS = ${IDLE_PSS_KB} KB (${IDLE_MB} MB) [gate: <= 60 MB, physical release build]"

echo "=== [4/6] FTS5 search benchmark ($RUNS runs/query, logcat SirkafBenchmark) ==="
"${ADB_T[@]}" shell am force-stop org.sirkaf.app >/dev/null 2>&1 || true
"${ADB_T[@]}" logcat -c 2>/dev/null || true
"${ADB_T[@]}" shell am start -n org.sirkaf.app/.MainActivity \
    --ez sirkaf_debug_benchmark true --ei sirkaf_debug_benchmark_runs "$RUNS" >/dev/null
SUITE_LINE=""
for _ in $(seq 1 120); do
    SUITE_LINE="$("${ADB_T[@]}" logcat -d -s SirkafBenchmark 2>/dev/null | grep 'SUITE_DONE' || true)"
    if [[ -n "$SUITE_LINE" ]]; then break; fi
    sleep 5
done
if [[ -z "$SUITE_LINE" ]]; then
    echo "FAIL: no SirkafBenchmark SUITE_DONE within 600 s — dump of captured lines follows:" >&2
    "${ADB_T[@]}" logcat -d -s SirkafBenchmark >&2 || true
    exit 1
fi
"${ADB_T[@]}" logcat -d -s SirkafBenchmark | awk '/p50=|run start|SUITE_DONE/ { print "    " $0 }'
P50_ALL="$(printf '%s\n' "$SUITE_LINE" | sed -n 's/.*p50_all=\([0-9.]*\).*/\1/p')"
P95_ALL="$(printf '%s\n' "$SUITE_LINE" | sed -n 's/.*p95_all=\([0-9.]*\).*/\1/p')"
MAX_ALL="$(printf '%s\n' "$SUITE_LINE" | sed -n 's/.*max_all=\([0-9.]*\).*/\1/p')"
if [[ -z "$P50_ALL" || -z "$P95_ALL" ]]; then
    echo "FAIL: could not extract p50_all/p95_all from: $SUITE_LINE" >&2
    exit 1
fi
echo "OK: P50=${P50_ALL:-?} ms  P95=${P95_ALL:-?} ms  max=${MAX_ALL:-?} ms [gate: P95 <= 50 ms, physical release build]"

echo "=== [5/6] Optional PCAP summary ==="
if [[ -n "$PCAP_FILE" ]]; then
    if [[ ! -f "$PCAP_FILE" ]]; then
        echo "WARN: pcap file not found: $PCAP_FILE (skipping)" >&2
    elif command -v tshark >/dev/null 2>&1; then
        TOTAL_PKTS="$(tshark -r "$PCAP_FILE" 2>/dev/null | wc -l)"
        REMOTE_DSTS="$(tshark -r "$PCAP_FILE" -T fields -e ip.dst -e ipv6.dst 2>/dev/null |
            grep -vE '^(10\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.|fe80|ff02|::1|127\.|$)' |
            sort -u | awk 'NF { print "      " $0 }' || true)"
        echo "OK: pcap total packets = $TOTAL_PKTS"
        if [[ -n "$REMOTE_DSTS" ]]; then
            echo "WARN: non-local destination addresses observed (verify they are OS/emulator traffic, not app egress — the offline flavor holds zero permissions):" >&2
            printf '%s\n' "$REMOTE_DSTS" >&2
        else
            echo "OK: no non-local destination addresses in capture"
        fi
    else
        echo "WARN: tshark not found — install wireshark-cli for pcap analysis (skipping)" >&2
    fi
else
    echo "SKIP: no --pcap given (for the full offline audit, boot the AVD with: emulator -avd <name> -no-window -tcpdump capture.pcap)"
fi

echo "=== [6/6] Report ==="
cat <<REPORT
target          : $SERIAL (model=$MODEL api=$API_LEVEL abi=$ABI emulated=$EMULATED)
build           : offline DEBUG (benchmark hook compiled out of release builds)
runs per query  : $RUNS  (suite: $(grep -c 'p50=' <("${ADB_T[@]}" logcat -d -s SirkafBenchmark) || echo '?') queries logged)
idle TOTAL PSS  : ${IDLE_MB} MB          (physical-release gate: <= 60 MB)
FTS5 P50 / P95  : ${P50_ALL:-?} / ${P95_ALL:-?} ms  (physical-release gate: P95 <= 50 ms)
FTS5 max        : ${MAX_ALL:-?} ms
REPORT
if [[ "$EMULATED" == "yes" ]]; then
    echo "NOTE: emulated target — latency and RAM are ENGINEERING REFERENCE ONLY (debug build + emulation overhead)."
    echo "      The scorecard's human sign-off gate remains: physical 2-3 GB RAM Android 8/9 hardware, release build."
fi
echo "=== SIRKAF LEGACY BENCHMARK HARNESS DONE ==="
