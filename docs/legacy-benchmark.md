# Legacy-Device Benchmark & Sign-Off Runbook (Phase 6B)

How to produce the `AGENTS.md` §4.1 legacy evidence — on an **emulated** Android 8/9 AVD today, and on **physical** 2–3 GB RAM Android 8/9 hardware once a test device is available. Both use the same harness:

```bash
./scripts/benchmark-legacy-device.sh [-s SERIAL] [-n RUNS] [--skip-install] [--pcap FILE]
```

## What it measures

1. **Idle RAM** — `dumpsys meminfo` TOTAL PSS after a plain launch and 12 s settle.
2. **FTS5 search latency** — the debug-build-only benchmark hook (`Benchmark.kt`) runs a fixed suite of 10 predefined non-PHI queries (all four languages) × N runs against the active pack and logs per-query and overall P50/P95/max under logcat tag `SirkafBenchmark`; the harness polls for the final `SUITE_DONE` line and parses it.
3. **Optional PCAP summary** (`--pcap`) — total packet count and non-local destination check over a capture made by booting the emulator with `-tcpdump`.

## Honesty model (read before quoting numbers)

- The hook exists **only in debug builds**, which carry debug overhead: latency is a conservative *upper* bound and idle RAM includes debug-build cost.
- On **emulators**, latency is additionally non-representative (CPU emulation/translation). Emulator runs are engineering smoke evidence, not gate closures.
- The authoritative scorecard gates — **P95 FTS5 ≤ 50 ms**, **idle RAM ≤ 60 MB** — are closed only by a **release build on physical 2–3 GB RAM Android 8/9 hardware with human sign-off**. That gate remains open until a test device is acquired.

## Creating a legacy Android 8/9 environment — the hard truth (verified 2026-12-20)

Sirkaf APKs ship ARM-only native libraries (`arm64-v8a`, `armeabi-v7a`), and on an **x86_64 host** current Google tooling provides **no way** to emulate Android 8/9 for them:

| Path | Verified result |
|---|---|
| API 26–28 `x86`/`x86_64` system images | **No ARM translation** — `adb install` fails `INSTALL_FAILED_NO_MATCHING_ABIS` (and `android-27;google_apis;x86_64` is no longer published) |
| API 26/27 `arm64-v8a` system images | Emulator refuses to boot on x86_64: `FATAL: QEMU2 emulator does not support arm64 CPU architecture` |
| `armeabi-v7a` system images | Only published up to **API 25** — below Sirkaf's `minSdk 26`, useless |

Therefore:

- **On an ARM host** (Apple Silicon, ARM Linux): `system-images;android-27;google_apis;arm64-v8a` boots natively and runs the arm64 APK natively — the benchmark harness works there exactly as documented below.
- **On an x86_64 host**: use a modern AVD (API 30+) for **harness validation and modern reference numbers only** (those images include ARM translation). The legacy 8/9 gates can only be closed by **physical hardware**.

```bash
# ARM-host legacy environment (or reference for a physical-device session):
SDK="$ANDROID_HOME"
"$SDK/cmdline-tools/latest/bin/sdkmanager" "system-images;android-27;google_apis;arm64-v8a"
echo no | "$SDK/cmdline-tools/latest/bin/avdmanager" create avd \
    -n sirkaf-api27 -k "system-images;android-27;google_apis;arm64-v8a" \
    -d pixel --tag google_apis
# Constrain the device to the legacy 2 GB RAM target class:
sed -i 's/hw.ramSize=.*/hw.ramSize=2048/' ~/.android/avd/sirkaf-api27.avd/config.ini
```

## Running the benchmark

```bash
# Harness validation + modern reference (any host; API 30+ AVD includes
# ARM translation, so the arm64 debug APK installs):
"$ANDROID_HOME/emulator/emulator" -avd <modern-avd> -no-window -no-audio \
    -no-boot-anim -tcpdump /tmp/opencode/sirkaf-legacy.pcap &
adb wait-for-device && adb shell 'while [[ -z "$(getprop sys.boot_completed)" ]]; do sleep 2; done'

./scripts/benchmark-legacy-device.sh -n 20
./scripts/benchmark-legacy-device.sh --skip-install --pcap /tmp/opencode/sirkaf-legacy.pcap | awk 'NR==1'

# Legacy Android 8/9 (ARM HOST only — see the constraint table above):
#   boot sirkaf-api27 (created above) exactly the same way, then run the
#   same harness command. On x86_64 hosts this cannot work — verify on
#   physical hardware instead (next section).
```

## Running on physical hardware (later — closes the scorecard gate)

```bash
# Enable USB debugging on the phone, plug it in, then:
./scripts/benchmark-legacy-device.sh -s <serial> -n 50
```

Record the printed report (API level, RAM, P50/P95/max) plus device model in the Phase 6B sign-off note, and flip the two *Pending* scorecard cells in `PLAN.md` §4 to PASS with the measured values.
