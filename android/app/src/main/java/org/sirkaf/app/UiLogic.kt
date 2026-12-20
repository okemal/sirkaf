package org.sirkaf.app

import java.io.InputStream
import java.io.OutputStream
import java.time.LocalDate
import java.util.Locale
import kotlin.math.abs
import kotlin.math.ceil
import uniffi.sirkaf.EstradiolPresetFfi
import uniffi.sirkaf.LabUnitFfi
import uniffi.sirkaf.PkCurveFfi
import uniffi.sirkaf.PkPointFfi
import uniffi.sirkaf.SearchHitFfi
import uniffi.sirkaf.TestosteronePresetFfi
import uniffi.sirkaf.TtlStatusFfi

enum class TtlBannerKind { EXPIRED, CLOCK_SKEW }

enum class MainTab { SEARCH, CALCULATORS, PACK }

enum class CalculatorTab { LAB, VOLUME, PK }

fun swappedIndices(fromIndex: Int, toIndex: Int, itemCount: Int): Pair<Int, Int>? {
    if (itemCount < 2) return null
    if (fromIndex !in 0 until itemCount || toIndex !in 0 until itemCount) return null
    if (fromIndex == toIndex) return null
    return toIndex to fromIndex
}

data class TtlBannerSpec(val kind: TtlBannerKind, val days: UInt)

data class DebugQaOverrides(val rtlLocale: String?, val nightMode: Boolean?)

private val SAMPLE_FRACTIONS = listOf(
    0.0, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 1.0,
)

private val JURISDICTION_FILTERS = listOf<String?>(null, "GLOBAL", "TR")
private val LANGUAGE_FILTERS = listOf<String?>(null, "en", "tr", "kmr", "ar")

fun parseDecimalInput(raw: String): Double? {
    val trimmed = raw.trim().replace(',', '.')
    if (trimmed.isEmpty() || trimmed.count { it == '.' } > 1) return null
    val value = trimmed.toDoubleOrNull() ?: return null
    if (!value.isFinite()) return null
    return value
}

fun formatDecimal(value: Double, decimals: Int = 2): String {
    val safe = if (value.isFinite()) value else 0.0
    return String.format(Locale.US, "%.${decimals.coerceAtLeast(0)}f", safe)
}

/**
 * Formats a finite number up to [maxDecimals] places without trailing zeroes
 * or negative zero (e.g., 100.0000 -> "100", 0.2500 -> "0.25", 367.1234 -> "367.1234").
 */
fun formatCompactDecimal(value: Double, maxDecimals: Int = 4): String {
    val raw = formatDecimal(value, maxDecimals)
    val stripped = if ('.' in raw) raw.trimEnd('0').trimEnd('.') else raw
    return if (stripped == "-0" || stripped.isEmpty()) "0" else stripped
}

data class PkCurveSummary(
    val peakConcentration: Double,
    val peakTimeDays: Double,
    val troughConcentration: Double,
    val troughTimeDays: Double,
)

fun summarizePkCurve(points: List<PkPointFfi>): PkCurveSummary? {
    val finite = points.filter { it.timeDays.isFinite() && it.medianConcentration.isFinite() }
    if (finite.isEmpty()) return null
    val peak = finite.maxBy { it.medianConcentration }
    // For repeat-dose steady state, trough is the minimum across the cycle; for
    // single-dose curves starting at 0 at t=0, use the end-of-interval trough if available.
    val trough = if (finite.size > 1 && finite.first().medianConcentration == 0.0 && finite.last().medianConcentration > 0.0) {
        finite.last()
    } else {
        finite.minBy { it.medianConcentration }
    }
    return PkCurveSummary(
        peakConcentration = peak.medianConcentration,
        peakTimeDays = peak.timeDays,
        troughConcentration = trough.medianConcentration,
        troughTimeDays = trough.timeDays,
    )
}

fun ttlBannerSpec(status: TtlStatusFfi): TtlBannerSpec? = when (status) {
    is TtlStatusFfi.Fresh -> null
    is TtlStatusFfi.Expired -> TtlBannerSpec(TtlBannerKind.EXPIRED, status.overdueDays)
    is TtlStatusFfi.ClockSkewSuspected ->
        TtlBannerSpec(TtlBannerKind.CLOCK_SKEW, status.futureDeltaDays)
}

fun jurisdictionFilterAt(position: Int): String? =
    JURISDICTION_FILTERS.getOrNull(position)

fun languageFilterAt(position: Int): String? =
    LANGUAGE_FILTERS.getOrNull(position)

fun pkSampleTimes(intervalDays: Double): List<Double> {
    if (!intervalDays.isFinite() || intervalDays <= 0.0) return emptyList()
    return SAMPLE_FRACTIONS.map { fraction -> intervalDays * fraction }
}

enum class VerifyingKeyProblem { MISSING, INVALID }

/**
 * One selectable entry of the PK preset spinner: either an approved estradiol
 * ester preset (concentrations in `pg/mL`) or a Phase 6B testosterone ester
 * preset (SI `nmol/L`, displayed as `ng/dL` via the verified Rust converter).
 */
sealed interface PkPresetChoice {
    data class Estradiol(val preset: EstradiolPresetFfi) : PkPresetChoice
    data class Testosterone(val preset: TestosteronePresetFfi) : PkPresetChoice
}

/** Ordered PK preset spinner entries: estradiol esters first, then testosterone. */
val PK_PRESET_CHOICES: List<PkPresetChoice> = listOf(
    PkPresetChoice.Estradiol(EstradiolPresetFfi.EB_IM),
    PkPresetChoice.Estradiol(EstradiolPresetFfi.EV_IM),
    PkPresetChoice.Estradiol(EstradiolPresetFfi.EC_IM),
    PkPresetChoice.Estradiol(EstradiolPresetFfi.EEN_IM),
    PkPresetChoice.Estradiol(EstradiolPresetFfi.EUN_IM),
    PkPresetChoice.Testosterone(TestosteronePresetFfi.TP_IM),
    PkPresetChoice.Testosterone(TestosteronePresetFfi.TE_IM),
    PkPresetChoice.Testosterone(TestosteronePresetFfi.TC_IM),
    PkPresetChoice.Testosterone(TestosteronePresetFfi.TU_IM),
)

fun pkPresetChoiceAt(position: Int): PkPresetChoice? = PK_PRESET_CHOICES.getOrNull(position)

/**
 * Multiplies every concentration in the curve (points + cycle mean) by
 * [factor] while preserving time values, evidence quality, and band
 * multipliers. Used to convert SI `nmol/L` testosterone curves to `ng/dL`
 * for display; the factor itself is obtained from the verified Rust
 * `convertLabValue` path so no magic constant lives in Kotlin.
 */
fun scalePkCurveConcentrations(curve: PkCurveFfi, factor: Double): PkCurveFfi = PkCurveFfi(
    points = curve.points.map { pt ->
        PkPointFfi(
            timeDays = pt.timeDays,
            medianConcentration = pt.medianConcentration * factor,
            lowBandConcentration = pt.lowBandConcentration * factor,
            highBandConcentration = pt.highBandConcentration * factor,
        )
    },
    cycleMeanConcentration = curve.cycleMeanConcentration * factor,
    evidenceQuality = curve.evidenceQuality,
    bandLowMultiplier = curve.bandLowMultiplier,
    bandHighMultiplier = curve.bandHighMultiplier,
)

fun verifyingKeyProblem(keyHex: String): VerifyingKeyProblem? {
    val clean = keyHex.trim()
    if (clean.isEmpty()) return VerifyingKeyProblem.MISSING
    if (clean.length != 64 || clean.any { it !in '0'..'9' && it !in 'a'..'f' && it !in 'A'..'F' }) {
        return VerifyingKeyProblem.INVALID
    }
    return null
}

fun parseDebugQaOverrides(rtlLocale: String?, nightMode: String?): DebugQaOverrides? {
    val locale = rtlLocale?.let(::debugExtraString)?.trim()?.lowercase(Locale.US)
        ?.takeIf { it == "ar" }
    val night = when (debugExtraString(nightMode)?.trim()?.lowercase(Locale.US)) {
        "yes", "true", "1" -> true
        "no", "false", "0" -> false
        else -> null
    }
    if (locale == null && night == null) return null
    return DebugQaOverrides(locale, night)
}

fun debugExtraString(value: Any?): String? = when (value) {
    is String -> value
    is Boolean -> value.toString()
    is Int -> value.toString()
    else -> null
}

fun debugExtraBoolean(value: Any?): Boolean = when (value) {
    is Boolean -> value
    is String -> value.trim().equals("true", ignoreCase = true) || value.trim() == "1"
    else -> false
}

fun labUnitLabel(unit: LabUnitFfi): String = when (unit) {
    LabUnitFfi.PG_PER_ML -> "pg/mL"
    LabUnitFfi.PMOL_PER_L -> "pmol/L"
    LabUnitFfi.NG_PER_DL -> "ng/dL"
    LabUnitFfi.NMOL_PER_L -> "nmol/L"
    LabUnitFfi.NG_PER_ML -> "ng/mL"
    LabUnitFfi.MIU_PER_ML -> "mIU/mL"
    LabUnitFfi.MIU_PER_L -> "mIU/L"
    LabUnitFfi.IU_PER_L -> "IU/L"
    LabUnitFfi.UIU_PER_ML -> "µIU/mL"
    LabUnitFfi.MEQ_PER_L -> "mEq/L"
    LabUnitFfi.MMOL_PER_L -> "mmol/L"
    LabUnitFfi.MG_PER_DL -> "mg/dL"
    LabUnitFfi.UMOL_PER_L -> "µmol/L"
    LabUnitFfi.PERCENT -> "%"
    LabUnitFfi.PROPORTION -> "proportion (0–1)"
    LabUnitFfi.G_PER_DL -> "g/dL"
    LabUnitFfi.G_PER_L -> "g/L"
    LabUnitFfi.U_PER_L -> "U/L"
}

fun formatRelativeDifference(a: Double, b: Double): Double =
    if (a == b) 0.0 else abs(a - b) / maxOf(abs(a), abs(b), 1e-12)

/**
 * Deterministic nearest-rank percentile over ascending-sorted samples.
 *
 * Nearest-rank (CEIL(p/100 * n) as 1-based rank) is used instead of linear
 * interpolation so benchmark reports are bit-reproducible and simple to
 * cross-check against `awk` on the host side. Returns `null` for empty
 * input; `p` is clamped to 0..100.
 */
fun percentileNearestRank(sortedSamples: List<Double>, p: Int): Double? {
    if (sortedSamples.isEmpty()) return null
    val clamped = p.coerceIn(0, 100)
    val n = sortedSamples.size
    val rank = ((clamped.toDouble() / 100.0) * n.toDouble()).let {
        maxOf(1.0, ceil(it)).toInt()
    }
    return sortedSamples[(rank - 1).coerceAtMost(n - 1)]
}

fun shouldEnforceFlagSecure(isDebugBuild: Boolean, allowDebugScreenshots: Boolean): Boolean =
    !isDebugBuild || !allowDebugScreenshots

/**
 * Copies at most [maxBytes] from [source] to [destination].
 *
 * Returns `true` when the whole source was copied within budget, and `false`
 * when the source exceeds the ceiling (only the budgeted prefix is written).
 * This lets oversized user-selected import files fail fast instead of filling
 * cache storage or exhausting memory on legacy 2–3 GB RAM devices.
 */
fun copyUpTo(source: InputStream, destination: OutputStream, maxBytes: Long): Boolean {
    require(maxBytes >= 0L) { "maxBytes must be non-negative" }
    val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
    var remaining = maxBytes
    while (remaining > 0L) {
        val read = source.read(buffer, 0, minOf(remaining, buffer.size.toLong()).toInt())
        if (read < 0) {
            return true
        }
        destination.write(buffer, 0, read)
        remaining -= read.toLong()
    }
    // Budget exhausted: any further byte means the source is over the ceiling.
    return source.read() < 0
}

fun shouldShowRagControls(flavorEnabled: Boolean, nativeCompiled: Boolean): Boolean =
    flavorEnabled && nativeCompiled

fun isValidHttpsRagUrl(raw: String): Boolean {
    val trimmed = raw.trim()
    if (trimmed != raw || trimmed.any { it.isWhitespace() || it.isISOControl() }) return false
    if (!trimmed.startsWith("https://")) return false
    val rest = trimmed.removePrefix("https://")
    val authority = rest.substringBefore('/').substringBefore('?').substringBefore('#')
    return authority.isNotEmpty() && !authority.startsWith(':') && '@' !in authority
}

fun parseDebugTodayUtc(raw: String?): String? {
    val clean = raw?.trim() ?: return null
    if (clean.length != 10) return null
    return try {
        LocalDate.parse(clean).toString().takeIf { it == clean }
    } catch (_: Exception) {
        null
    }
}

fun resolveTodayUtc(systemTodayUtc: String, isDebugBuild: Boolean, debugRaw: String?): String =
    if (isDebugBuild) parseDebugTodayUtc(debugRaw) ?: systemTodayUtc else systemTodayUtc

data class SearchHitMetadata(
    val evidenceTier: String,
    val contentMode: String,
    val language: String,
    val jurisdiction: String,
    val license: String,
    val lastVerified: String,
    val reviewCycleDays: Int,
    val ragEligible: String,
) {
    fun asFormatArgs(): Array<Any> = arrayOf(
        evidenceTier,
        contentMode,
        language,
        jurisdiction,
        license,
        lastVerified,
        reviewCycleDays,
        ragEligible,
    )
}

fun searchHitMetadata(
    hit: SearchHitFfi,
    yesLabel: String,
    noLabel: String,
): SearchHitMetadata = SearchHitMetadata(
    evidenceTier = hit.evidenceTier,
    contentMode = hit.contentMode,
    language = hit.language,
    jurisdiction = hit.jurisdiction,
    license = hit.license,
    lastVerified = hit.lastVerified,
    reviewCycleDays = hit.reviewCycleDays.toInt(),
    ragEligible = if (hit.ragEligible) yesLabel else noLabel,
)

fun searchHitMetadataArgs(
    hit: SearchHitFfi,
    yesLabel: String,
    noLabel: String,
): Array<Any> = searchHitMetadata(hit, yesLabel, noLabel).asFormatArgs()
