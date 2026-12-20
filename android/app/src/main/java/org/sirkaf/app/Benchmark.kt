package org.sirkaf.app

import android.os.SystemClock
import android.util.Log
import java.util.Locale
import uniffi.sirkaf.SirkafOfflineKb

/** Per-query timing statistics from one benchmark run (all values in milliseconds). */
data class BenchmarkQueryStats(
    val query: String,
    val samplesMs: List<Double>,
) {
    private val sorted: List<Double> get() = samplesMs.sorted()

    val p50Ms: Double? get() = percentileNearestRank(sorted, 50)
    val p95Ms: Double? get() = percentileNearestRank(sorted, 95)
    val maxMs: Double? get() = samplesMs.maxOrNull()
    val meanMs: Double? get() = samplesMs.takeIf { it.isNotEmpty() }?.let { it.sum() / it.size }
}

/** Full suite report over [queries], printable to logcat under [SearchBenchmark.LOG_TAG]. */
data class BenchmarkReport(
    val queries: List<BenchmarkQueryStats>,
    val runsPerQuery: Int,
    val todayUtc: String,
) {
    val totalSamples: Int get() = queries.sumOf { it.samplesMs.size }

    private val allSorted: List<Double> get() = queries.flatMap { it.samplesMs }.sorted()

    val p50AllMs: Double? get() = percentileNearestRank(allSorted, 50)
    val p95AllMs: Double? get() = percentileNearestRank(allSorted, 95)
    val maxAllMs: Double? get() = allSorted.maxOrNull()

    /** Emits stable, host-parseable lines: one per query plus a final SUITE_DONE. */
    fun logToLogcat() {
        Log.i(SearchBenchmark.LOG_TAG, "run start queries=${queries.size} runsPerQuery=$runsPerQuery today=$todayUtc")
        queries.forEachIndexed { idx, q ->
            Log.i(
                SearchBenchmark.LOG_TAG,
                "q=${idx + 1}/${queries.size} \"${q.query}\" n=${q.samplesMs.size}" +
                    " p50=${fmt(q.p50Ms)} p95=${fmt(q.p95Ms)} max=${fmt(q.maxMs)} mean=${fmt(q.meanMs)}",
            )
        }
        Log.i(
            SearchBenchmark.LOG_TAG,
            "SUITE_DONE queries=${queries.size} samples=$totalSamples" +
                " p50_all=${fmt(p50AllMs)} p95_all=${fmt(p95AllMs)} max_all=${fmt(maxAllMs)}",
        )
    }

    private fun fmt(v: Double?): String = if (v == null) "n/a" else String.format(Locale.US, "%.3f", v)
}

/**
 * Debug-build-only FTS5 search benchmark (AGENTS.md §4.1 legacy-device gates).
 *
 * Runs a fixed suite of predefined, non-PHI queries — covering all four
 * supported languages and corpus areas — repeatedly against the active
 * knowledge pack and reports P50/P95/max latency per query and overall to
 * logcat. Nothing is persisted; the only data emitted is query text that
 * ships in the APK plus timing numbers.
 */
object SearchBenchmark {
    const val LOG_TAG = "SirkafBenchmark"

    const val DEFAULT_RUNS_PER_QUERY = 20
    const val MAX_RUNS_PER_QUERY = 200
    const val WARMUP_RUNS = 2

    /** Predefined non-PHI queries (multilingual, matching the seed corpus). */
    val QUERIES: List<String> = listOf(
        "estradiol valerate",
        "testosterone enanthate",
        "hematocrit",
        "bloodwork monitoring",
        "sterile injection",
        "fertility preservation",
        "sağlık ışık",
        "TMK madde 40",
        "tenduristî qanûna",
        "الاعتراف القانوني",
    )

    fun clampRunsPerQuery(requested: Int): Int =
        if (requested < 1) DEFAULT_RUNS_PER_QUERY else requested.coerceAtMost(MAX_RUNS_PER_QUERY)

    /**
     * Executes the suite synchronously — call from a background dispatcher.
     * Each sample is one full FTS5 `search` round trip (query text in,
     * ranked hits out) exactly as the search tab performs it.
     */
    fun run(handle: SirkafOfflineKb, todayUtc: String, runsPerQuery: Int): BenchmarkReport {
        val runs = clampRunsPerQuery(runsPerQuery)
        val stats = QUERIES.map { query ->
            // Untimed warmup: absorb first-run code translation / JIT / page-cache
            // effects so the timed samples reflect steady-state search cost.
            repeat(WARMUP_RUNS) {
                handle.search(query, todayUtc, null, null, 20u)
            }
            val samples = ArrayList<Double>(runs)
            repeat(runs) {
                val t0 = SystemClock.elapsedRealtimeNanos()
                handle.search(query, todayUtc, null, null, 20u)
                val dtMs = (SystemClock.elapsedRealtimeNanos() - t0) / 1_000_000.0
                samples.add(dtMs)
            }
            BenchmarkQueryStats(query, samples)
        }
        return BenchmarkReport(queries = stats, runsPerQuery = runs, todayUtc = todayUtc)
    }
}
