package org.sirkaf.app

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.util.Locale
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.sirkaf.EstradiolPresetFfi
import uniffi.sirkaf.LabUnitFfi
import uniffi.sirkaf.PkCurveFfi
import uniffi.sirkaf.PkEvidenceQualityFfi
import uniffi.sirkaf.PkPointFfi
import uniffi.sirkaf.TestosteronePresetFfi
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
    fun pkPresetChoices_mapSpinnerPositionsInEstradiolThenTestosteroneOrder() {
        assertEquals(9, PK_PRESET_CHOICES.size)
        assertEquals(PkPresetChoice.Estradiol(EstradiolPresetFfi.EB_IM), pkPresetChoiceAt(0))
        assertEquals(PkPresetChoice.Estradiol(EstradiolPresetFfi.EV_IM), pkPresetChoiceAt(1))
        assertEquals(PkPresetChoice.Estradiol(EstradiolPresetFfi.EUN_IM), pkPresetChoiceAt(4))
        assertEquals(PkPresetChoice.Testosterone(TestosteronePresetFfi.TP_IM), pkPresetChoiceAt(5))
        assertEquals(PkPresetChoice.Testosterone(TestosteronePresetFfi.TE_IM), pkPresetChoiceAt(6))
        assertEquals(PkPresetChoice.Testosterone(TestosteronePresetFfi.TC_IM), pkPresetChoiceAt(7))
        assertEquals(PkPresetChoice.Testosterone(TestosteronePresetFfi.TU_IM), pkPresetChoiceAt(8))
        assertNull(pkPresetChoiceAt(99))
    }

    @Test
    fun scalePkCurveConcentrations_scalesCurvesAndPreservesShapeMetadata() {
        val curve = PkCurveFfi(
            points = listOf(
                PkPointFfi(timeDays = 0.5, medianConcentration = 10.0, lowBandConcentration = 6.0, highBandConcentration = 16.5),
                PkPointFfi(timeDays = 7.0, medianConcentration = 4.0, lowBandConcentration = 2.4, highBandConcentration = 6.6),
            ),
            cycleMeanConcentration = 8.0,
            evidenceQuality = PkEvidenceQualityFfi.LOW_HIGH_UNCERTAINTY,
            bandLowMultiplier = 0.5,
            bandHighMultiplier = 2.0,
        )
        val scaled = scalePkCurveConcentrations(curve, 28.8431)

        assertEquals(0.5, scaled.points[0].timeDays, 0.0)
        assertEquals(288.431, scaled.points[0].medianConcentration, 1e-9)
        assertEquals(173.0586, scaled.points[0].lowBandConcentration, 1e-4)
        assertEquals(475.9112, scaled.points[0].highBandConcentration, 1e-3)
        assertEquals(115.3724, scaled.points[1].medianConcentration, 1e-4)
        assertEquals(230.7448, scaled.cycleMeanConcentration, 1e-4)
        // Shape metadata (time axis, evidence grade, band multipliers) is untouched.
        assertEquals(PkEvidenceQualityFfi.LOW_HIGH_UNCERTAINTY, scaled.evidenceQuality)
        assertEquals(0.5, scaled.bandLowMultiplier, 0.0)
        assertEquals(2.0, scaled.bandHighMultiplier, 0.0)
        // Band ordering invariants survive scaling.
        for (pt in scaled.points) {
            assertTrue(pt.lowBandConcentration <= pt.medianConcentration)
            assertTrue(pt.highBandConcentration >= pt.medianConcentration)
        }
    }

    @Test
    fun percentileNearestRank_isDeterministicAcrossSampleCounts() {
        assertNull(percentileNearestRank(emptyList(), 50))

        val odd = listOf(1.0, 2.0, 3.0, 4.0, 5.0)
        assertEquals(3.0, percentileNearestRank(odd, 50)!!, 0.0)
        assertEquals(5.0, percentileNearestRank(odd, 95)!!, 0.0)
        assertEquals(1.0, percentileNearestRank(odd, 0)!!, 0.0)
        assertEquals(5.0, percentileNearestRank(odd, 100)!!, 0.0)

        val even = listOf(10.0, 20.0, 30.0, 40.0)
        assertEquals(20.0, percentileNearestRank(even, 50)!!, 0.0)
        assertEquals(40.0, percentileNearestRank(even, 95)!!, 0.0)

        // Out-of-range p is clamped, never crashes.
        assertEquals(10.0, percentileNearestRank(even, -5)!!, 0.0)
        assertEquals(40.0, percentileNearestRank(even, 250)!!, 0.0)
    }

    @Test
    fun searchBenchmark_clampsRunsAndCoversAllFourLanguages() {
        assertEquals(SearchBenchmark.DEFAULT_RUNS_PER_QUERY, SearchBenchmark.clampRunsPerQuery(0))
        assertEquals(SearchBenchmark.DEFAULT_RUNS_PER_QUERY, SearchBenchmark.clampRunsPerQuery(-3))
        assertEquals(1, SearchBenchmark.clampRunsPerQuery(1))
        assertEquals(7, SearchBenchmark.clampRunsPerQuery(7))
        assertEquals(SearchBenchmark.MAX_RUNS_PER_QUERY, SearchBenchmark.clampRunsPerQuery(500))

        assertTrue(SearchBenchmark.QUERIES.size >= 10)
        // Multilingual, non-PHI suite: en/tr/kmr/ar corpus coverage is baked in.
        assertTrue(SearchBenchmark.QUERIES.any { it.contains("TMK") })
        assertTrue(SearchBenchmark.QUERIES.any { it.contains("sağlık") })
        assertTrue(SearchBenchmark.QUERIES.any { it.contains("tenduristî") })
        assertTrue(SearchBenchmark.QUERIES.any { it.contains("الاعتراف") })
    }

    @Test
    fun searchBenchmarkStats_aggregateSamplesDeterministically() {
        val q1 = BenchmarkQueryStats("a", listOf(5.0, 3.0, 9.0, 1.0))
        assertEquals(9.0, q1.maxMs!!, 0.0)
        assertEquals(3.0, q1.p50Ms!!, 0.0)
        assertEquals(9.0, q1.p95Ms!!, 0.0)
        assertEquals(4.5, q1.meanMs!!, 1e-12)

        val q2 = BenchmarkQueryStats("b", listOf(2.0, 4.0))
        val report = BenchmarkReport(queries = listOf(q1, q2), runsPerQuery = 4, todayUtc = "2026-12-20")
        assertEquals(6, report.totalSamples)
        // All samples sorted: [1,2,3,4,5,9]; p50 -> ceil(3)=3rd -> 3.0; p95 -> ceil(5.7)=6th -> 9.0.
        assertEquals(3.0, report.p50AllMs!!, 0.0)
        assertEquals(9.0, report.p95AllMs!!, 0.0)
        assertEquals(9.0, report.maxAllMs!!, 0.0)

        val empty = BenchmarkReport(queries = emptyList(), runsPerQuery = 4, todayUtc = "2026-12-20")
        assertEquals(0, empty.totalSamples)
        assertNull(empty.p50AllMs)
        assertNull(empty.p95AllMs)
    }

    @Test
    fun copyUpTo_enforcesBudgetAndFailsClosedOnOversizedSources() {
        val data = ByteArray(1024) { (it % 251).toByte() }

        // Source exactly at budget: succeeds and copies everything.
        run {
            val output = ByteArrayOutputStream()
            assertTrue(copyUpTo(ByteArrayInputStream(data), output, 1024L))
            assertArrayEquals(data, output.toByteArray())
        }

        // Source under budget: succeeds and copies everything.
        run {
            val output = ByteArrayOutputStream()
            assertTrue(copyUpTo(ByteArrayInputStream(data), output, 2048L))
            assertArrayEquals(data, output.toByteArray())
        }

        // Source over budget: fails closed after copying only the budgeted prefix.
        run {
            val output = ByteArrayOutputStream()
            assertFalse(copyUpTo(ByteArrayInputStream(data), output, 100L))
            assertArrayEquals(data.copyOf(100), output.toByteArray())
        }

        // Empty source: succeeds with an empty copy.
        run {
            val output = ByteArrayOutputStream()
            assertTrue(copyUpTo(ByteArrayInputStream(ByteArray(0)), output, 10L))
            assertEquals(0, output.size())
        }

        // Zero budget: any non-empty source is over budget.
        run {
            val output = ByteArrayOutputStream()
            assertFalse(copyUpTo(ByteArrayInputStream(data), output, 0L))
            assertEquals(0, output.size())
        }
    }

    @Test
    fun productionPinnedKbVerifyingKeyReachesBuildConfigWellFormed() {
        // AGENTS.md §4.2 Stop Gate #2 guard: the committed production Ed25519
        // verifying key must reach BuildConfig as a valid 64-hex value so
        // signed-pack import can never silently ship disabled or broken.
        assertNull(verifyingKeyProblem(BuildConfig.SIRKAF_KB_VERIFYING_KEY_HEX))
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

    @Test
    fun formatCompactDecimal_stripsTrailingZerosWithoutLosingPrecision() {
        assertEquals("100", formatCompactDecimal(100.0, 4))
        assertEquals("0.25", formatCompactDecimal(0.2500, 4))
        assertEquals("367.1234", formatCompactDecimal(367.1234, 4))
        assertEquals("0", formatCompactDecimal(-0.0, 4))
        assertEquals("0", formatCompactDecimal(Double.NaN, 4))
    }

    @Test
    fun summarizePkCurve_computesPeakAndTroughForSingleDoseAndSteadyState() {
        assertNull(summarizePkCurve(emptyList()))

        val singleDose = listOf(
            PkPointFfi(0.0, 0.0, 0.0, 0.0),
            PkPointFfi(0.7, 1003.9, 602.3, 1656.4),
            PkPointFfi(7.0, 16.05, 9.63, 26.48),
        )
        val sdSummary = summarizePkCurve(singleDose)!!
        assertEquals(1003.9, sdSummary.peakConcentration, 1e-6)
        assertEquals(0.7, sdSummary.peakTimeDays, 1e-6)
        assertEquals(16.05, sdSummary.troughConcentration, 1e-6)
        assertEquals(7.0, sdSummary.troughTimeDays, 1e-6)

        val steadyState = listOf(
            PkPointFfi(0.0, 180.0, 108.0, 297.0),
            PkPointFfi(1.4, 420.5, 252.3, 693.8),
            PkPointFfi(7.0, 180.0, 108.0, 297.0),
        )
        val ssSummary = summarizePkCurve(steadyState)!!
        assertEquals(420.5, ssSummary.peakConcentration, 1e-6)
        assertEquals(180.0, ssSummary.troughConcentration, 1e-6)
    }

    @Test
    fun ragGuards_gateControlsAndValidateHttpsOnlyUrls() {
        assertFalse(shouldShowRagControls(flavorEnabled = false, nativeCompiled = false))
        assertFalse(shouldShowRagControls(flavorEnabled = false, nativeCompiled = true))
        assertFalse(shouldShowRagControls(flavorEnabled = true, nativeCompiled = false))
        assertTrue(shouldShowRagControls(flavorEnabled = true, nativeCompiled = true))

        assertTrue(isValidHttpsRagUrl("https://rag.example.org/v1/chat/completions"))
        assertFalse(isValidHttpsRagUrl("http://rag.example.org/v1/chat/completions"))
        assertFalse(isValidHttpsRagUrl("https://"))
        assertFalse(isValidHttpsRagUrl("https://user:pass@rag.example.org/v1"))
        assertFalse(isValidHttpsRagUrl(" https://rag.example.org/v1"))
    }

    @Test
    fun navigationEnumsAndUnitSwap_coverAllTabsAndRejectInvalidIndices() {
        assertEquals(listOf(MainTab.SEARCH, MainTab.CALCULATORS, MainTab.PACK), MainTab.values().toList())
        assertEquals(
            listOf(CalculatorTab.LAB, CalculatorTab.VOLUME, CalculatorTab.PK),
            CalculatorTab.values().toList(),
        )

        assertEquals(Pair(1, 0), swappedIndices(fromIndex = 0, toIndex = 1, itemCount = 2))
        assertEquals(Pair(2, 0), swappedIndices(fromIndex = 0, toIndex = 2, itemCount = 3))
        assertNull(swappedIndices(fromIndex = 0, toIndex = 0, itemCount = 2))
        assertNull(swappedIndices(fromIndex = 0, toIndex = 1, itemCount = 1))
        assertNull(swappedIndices(fromIndex = -1, toIndex = 1, itemCount = 2))
        assertNull(swappedIndices(fromIndex = 0, toIndex = 2, itemCount = 2))
    }
}
