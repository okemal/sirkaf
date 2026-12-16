package org.sirkaf.app

import java.time.LocalDate
import java.util.Locale
import kotlin.math.abs
import uniffi.sirkaf.LabUnitFfi
import uniffi.sirkaf.SearchHitFfi
import uniffi.sirkaf.TtlStatusFfi

enum class TtlBannerKind { EXPIRED, CLOCK_SKEW }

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

fun shouldEnforceFlagSecure(isDebugBuild: Boolean, allowDebugScreenshots: Boolean): Boolean =
    !isDebugBuild || !allowDebugScreenshots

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
