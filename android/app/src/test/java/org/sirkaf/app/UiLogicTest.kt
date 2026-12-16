package org.sirkaf.app

import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.sirkaf.LabUnitFfi
import uniffi.sirkaf.TtlStatusFfi

class UiLogicTest {

    @Test
    fun parseDecimalInput_acceptsDotAndCommaDecimalsAndRejectsNonFinite() {
        assertEquals(4.0, parseDecimalInput("4") ?: Double.NaN, 0.0)
        assertEquals(0.25, parseDecimalInput(" 0.25 ") ?: Double.NaN, 0.0)
        assertEquals(4.5, parseDecimalInput("4,5") ?: Double.NaN, 0.0)
        assertEquals(-1.0, parseDecimalInput("-1") ?: Double.NaN, 0.0)
        assertNull(parseDecimalInput(""))
        assertNull(parseDecimalInput("   "))
        assertNull(parseDecimalInput("abc"))
        assertNull(parseDecimalInput("NaN"))
        assertNull(parseDecimalInput("Infinity"))
        assertNull(parseDecimalInput("1,2,3"))
        assertNull(parseDecimalInput("1.2.3"))
    }

    @Test
    fun formatDecimal_isLocaleIndependentAndStable() {
        assertEquals("0.1000", formatDecimal(0.1, 4))
        assertEquals("1234.57", formatDecimal(1234.5678, 2))
        assertEquals("0", formatDecimal(0.0, 0))
    }

    @Test
    fun ttlBannerSpec_flagsExpiredAndClockSkewOnly() {
        assertNull(ttlBannerSpec(TtlStatusFfi.Fresh(ageDays = 0u, remainingDays = 180u)))

        val expired = ttlBannerSpec(TtlStatusFfi.Expired(ageDays = 500u, overdueDays = 320u))
        assertNotNull(expired)
        assertEquals(TtlBannerKind.EXPIRED, expired!!.kind)
        assertEquals(320u, expired.days)

        val skew = ttlBannerSpec(TtlStatusFfi.ClockSkewSuspected(futureDeltaDays = 900u))
        assertNotNull(skew)
        assertEquals(TtlBannerKind.CLOCK_SKEW, skew!!.kind)
        assertEquals(900u, skew.days)
    }

    @Test
    fun searchFilterMapping_mapsSpinnerPositionsToFfiArguments() {
        assertNull(jurisdictionFilterAt(0))
        assertEquals("GLOBAL", jurisdictionFilterAt(1))
        assertEquals("TR", jurisdictionFilterAt(2))
        assertNull(jurisdictionFilterAt(99))

        assertNull(languageFilterAt(0))
        assertEquals("en", languageFilterAt(1))
        assertEquals("tr", languageFilterAt(2))
        assertEquals("kmr", languageFilterAt(3))
        assertEquals("ar", languageFilterAt(4))
        assertNull(languageFilterAt(99))
    }

    @Test
    fun pkSampleTimes_scalesPresetFractionsAcrossInterval() {
        val times = pkSampleTimes(7.0)
        assertEquals(13, times.size)
        assertEquals(0.0, times.first(), 1e-12)
        assertEquals(7.0, times.last(), 1e-12)
        for (i in 1 until times.size) {
            assertTrue(times[i] > times[i - 1])
        }
        assertTrue(pkSampleTimes(0.0).isEmpty())
        assertTrue(pkSampleTimes(-1.0).isEmpty())
        assertTrue(pkSampleTimes(Double.NaN).isEmpty())
    }

    @Test
    fun verifyingKeyProblem_failsClosedUnless64HexChars() {
        assertNotNull(verifyingKeyProblem(""))
        assertNotNull(verifyingKeyProblem("   "))
        assertNotNull(verifyingKeyProblem("not-hex"))
        assertNotNull(verifyingKeyProblem("11".repeat(31)))
        assertNotNull(verifyingKeyProblem("zz".repeat(32)))
        assertNull(verifyingKeyProblem("11".repeat(32)))
        assertNull(verifyingKeyProblem("AB".repeat(32)))
        assertNull(verifyingKeyProblem("  " + "ab".repeat(32) + "\n"))
    }

    @Test
    fun debugQaOverrides_parsesKnownDebugExtrasOnly() {
        assertNull(parseDebugQaOverrides(null, null))
        assertNull(parseDebugQaOverrides("fr", "maybe"))

        val rtl = parseDebugQaOverrides("ar", null)
        assertEquals("ar", rtl?.rtlLocale)
        assertNull(rtl?.nightMode)

        val night = parseDebugQaOverrides(null, "yes")
        assertNull(night?.rtlLocale)
        assertEquals(true, night?.nightMode)

        val both = parseDebugQaOverrides("AR", "false")
        assertEquals("ar", both?.rtlLocale)
        assertEquals(false, both?.nightMode)
        assertFalse(both === night)
    }

    @Test
    fun unitLabels_areScientificNotation() {
        assertEquals("pg/mL", labUnitLabel(LabUnitFfi.PG_PER_ML))
        assertEquals("pmol/L", labUnitLabel(LabUnitFfi.PMOL_PER_L))
        assertEquals("ng/dL", labUnitLabel(LabUnitFfi.NG_PER_DL))
        assertEquals("nmol/L", labUnitLabel(LabUnitFfi.NMOL_PER_L))
        assertEquals("µIU/mL", labUnitLabel(LabUnitFfi.UIU_PER_ML))
        assertEquals("mEq/L", labUnitLabel(LabUnitFfi.MEQ_PER_L))
    }

    @Test
    fun debugExtraParsing_acceptsBooleanAndStringIntentExtras() {
        assertEquals("true", debugExtraString(true))
        assertEquals("false", debugExtraString(false))
        assertEquals("ar", debugExtraString("ar"))
        assertNull(debugExtraString(null))
        assertTrue(debugExtraBoolean(true))
        assertTrue(debugExtraBoolean("TRUE"))
        assertTrue(debugExtraBoolean("1"))
        assertFalse(debugExtraBoolean(false))
        assertFalse(debugExtraBoolean("0"))
        assertFalse(debugExtraBoolean(null))
        assertEquals(true, parseDebugQaOverrides(null, "true")?.nightMode)
        assertEquals(false, parseDebugQaOverrides(null, "false")?.nightMode)
    }

    @Test
    fun debugTodayOverride_acceptsOnlyStrictIsoDateInDebugBuilds() {
        assertEquals("2028-01-02", parseDebugTodayUtc("2028-01-02"))
        assertEquals("2028-01-02", parseDebugTodayUtc(" 2028-01-02 "))
        assertNull(parseDebugTodayUtc(null))
        assertNull(parseDebugTodayUtc(""))
        assertNull(parseDebugTodayUtc("2028-1-2"))
        assertNull(parseDebugTodayUtc("2028-02-30"))
        assertNull(parseDebugTodayUtc("not-a-date"))
        assertEquals(
            "2026-12-16",
            resolveTodayUtc("2026-12-16", isDebugBuild = false, debugRaw = "2028-01-02"),
        )
        assertEquals(
            "2028-01-02",
            resolveTodayUtc("2026-12-16", isDebugBuild = true, debugRaw = "2028-01-02"),
        )
        assertEquals(
            "2026-12-16",
            resolveTodayUtc("2026-12-16", isDebugBuild = true, debugRaw = "bad"),
        )
    }

    @Test
    fun searchHitMetadataArgs_usesJvmIntegralTypeForReviewCycleDays() {
        val hit = uniffi.sirkaf.SearchHitFfi(
            docId = "doc",
            jurisdiction = "GLOBAL",
            language = "en",
            evidenceTier = "tier_1_clinical",
            contentMode = "cited_summary",
            license = "CC-BY-SA-4.0",
            sourceCitation = "Citation",
            sourceUrl = "https://example.invalid",
            lastVerified = "2026-12-16",
            reviewCycleDays = 365u.toUShort(),
            title = "Title",
            body = "Body",
            ttlStatus = TtlStatusFfi.Fresh(ageDays = 0u, remainingDays = 365u),
            termCoverage = 1.0,
            titleCoverage = 1.0,
            ragEligible = true,
        )
        val args = searchHitMetadataArgs(hit, yesLabel = "yes", noLabel = "no")
        assertEquals(365, args[6])
        assertTrue(args[6] is Int)
        assertEquals("365", String.format(Locale.US, "%d", args[6]))
    }

    @Test
    fun flagSecure_enforcedOnReleaseAndByDefaultOnDebug_onlyDebugHookCanOptOut() {
        assertTrue(shouldEnforceFlagSecure(isDebugBuild = false, allowDebugScreenshots = false))
        assertTrue(shouldEnforceFlagSecure(isDebugBuild = false, allowDebugScreenshots = true))
        assertTrue(shouldEnforceFlagSecure(isDebugBuild = true, allowDebugScreenshots = false))
        assertFalse(shouldEnforceFlagSecure(isDebugBuild = true, allowDebugScreenshots = true))
    }
}
