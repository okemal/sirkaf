package org.sirkaf.app

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Typeface
import android.net.Uri
import android.os.Bundle
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.text.style.StyleSpan
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.CheckBox
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import java.io.File
import java.io.IOException
import java.time.LocalDate
import java.time.ZoneOffset
import java.util.Locale
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.sirkaf.EstradiolPresetFfi
import uniffi.sirkaf.GuardedQueryResponseFfi
import uniffi.sirkaf.HormoneEsterFfi
import uniffi.sirkaf.LabAnalyteFfi
import uniffi.sirkaf.LabUnitFfi
import uniffi.sirkaf.PackInfoFfi
import uniffi.sirkaf.PkEvidenceQualityFfi
import uniffi.sirkaf.RagFallbackReasonFfi
import uniffi.sirkaf.RagRequestConfigFfi
import uniffi.sirkaf.RagSummaryOutcomeFfi
import uniffi.sirkaf.RedFlagCategoryFfi
import uniffi.sirkaf.SanityNoticeFfi
import uniffi.sirkaf.SearchHitFfi
import uniffi.sirkaf.SirkafFfiException
import uniffi.sirkaf.SirkafOfflineKb
import uniffi.sirkaf.SyringeDeadSpacePresetFfi
import uniffi.sirkaf.TestosteronePresetFfi
import uniffi.sirkaf.TypoGuardAlertFfi
import uniffi.sirkaf.computeInjectionVolume
import uniffi.sirkaf.convertLabValue
import uniffi.sirkaf.evaluateEstradiolPkPreset
import uniffi.sirkaf.evaluateTestosteronePkPreset
import uniffi.sirkaf.hormoneEsterInfo
import uniffi.sirkaf.importVerifiedPack
import uniffi.sirkaf.sirkafIsRagHttpsCompiled
import uniffi.sirkaf.supportedUnitsForAnalyte
import uniffi.sirkaf.syringeDeadSpaceMl

class MainActivity : Activity() {

    private lateinit var contentScroll: ScrollView
    private lateinit var textAppTagline: TextView
    private lateinit var navTabSearch: Button
    private lateinit var navTabCalculators: Button
    private lateinit var navTabPack: Button
    private lateinit var tabPanelSearch: LinearLayout
    private lateinit var tabPanelCalculators: LinearLayout
    private lateinit var tabPanelPack: LinearLayout

    private lateinit var subtabCalcLab: Button
    private lateinit var subtabCalcVolume: Button
    private lateinit var subtabCalcPk: Button
    private lateinit var sectionLab: LinearLayout
    private lateinit var sectionVolume: LinearLayout
    private lateinit var sectionPk: LinearLayout

    private lateinit var buttonHelpLab: Button
    private lateinit var textHelpLab: TextView
    private lateinit var buttonHelpVolume: Button
    private lateinit var textHelpVolume: TextView
    private lateinit var buttonHelpPk: Button
    private lateinit var textHelpPk: TextView
    private lateinit var buttonHelpPack: Button
    private lateinit var textHelpPack: TextView

    private lateinit var inputQuery: EditText
    private lateinit var spinnerJurisdiction: Spinner
    private lateinit var spinnerLanguage: Spinner
    private lateinit var layoutRagControls: LinearLayout
    private lateinit var checkboxEnableRag: CheckBox
    private lateinit var layoutRagInputs: LinearLayout
    private lateinit var inputRagEndpoint: EditText
    private lateinit var inputRagModel: EditText
    private lateinit var inputRagToken: EditText
    private lateinit var buttonSearch: Button
    private lateinit var textSearchStatus: TextView
    private lateinit var cardRagSummary: LinearLayout
    private lateinit var textRagBadge: TextView
    private lateinit var textRagBody: TextView
    private lateinit var textRagCitations: TextView
    private lateinit var searchResultsContainer: LinearLayout

    private lateinit var spinnerLabAnalyte: Spinner
    private lateinit var spinnerLabFrom: Spinner
    private lateinit var spinnerLabTo: Spinner
    private lateinit var buttonLabSwap: Button
    private lateinit var inputLabValue: EditText
    private lateinit var buttonLabConvert: Button
    private lateinit var textLabResult: TextView

    private lateinit var inputDoseMg: EditText
    private lateinit var inputConcentrationMgMl: EditText
    private lateinit var spinnerDeadSpace: Spinner
    private lateinit var spinnerEster: Spinner
    private lateinit var buttonVolume: Button
    private lateinit var textVolumeResult: TextView
    private lateinit var textVolumeAlert: TextView

    private lateinit var spinnerPkPreset: Spinner
    private lateinit var inputPkDoseMg: EditText
    private lateinit var inputPkIntervalDays: EditText
    private lateinit var checkboxPkSteadyState: CheckBox
    private lateinit var buttonPk: Button
    private lateinit var pkCurveView: PkCurveView
    private lateinit var textPkResult: TextView
    private lateinit var buttonPkToggleTable: Button
    private lateinit var textPkTable: TextView

    private lateinit var textPackInfo: TextView
    private lateinit var buttonPickPack: Button
    private lateinit var buttonPickManifest: Button
    private lateinit var textImportFiles: TextView
    private lateinit var buttonImportPack: Button
    private lateinit var textImportStatus: TextView
    private lateinit var buttonEmergency: Button

    private val uiScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private var kb: SirkafOfflineKb? = null
    private var kbInfo: PackInfoFfi? = null
    private var activeFromImport = false
    private var packReady = false
    private var packBusy = true
    private var enforceFlagSecure = true

    private var labUnitsJob: Job? = null
    private var labCurrentUnits: List<LabUnitFfi> = emptyList()
    private var labUnitsReady = false
    private var labBusy = false
    private var volumeBusy = false
    private var pkBusy = false
    private var pkTableExpanded = false
    private var pkTablePointCount = 0
    private var activeMainTab = MainTab.SEARCH
    private var activeCalculatorTab = CalculatorTab.LAB
    private var ragAvailable = false
    private var ragConsented = false

    private var benchmarkRequested = false
    private var benchmarkRunsRequested = SearchBenchmark.DEFAULT_RUNS_PER_QUERY
    private var benchmarkStarted = false

    private var pendingPackUri: Uri? = null
    private var pendingManifestUri: Uri? = null

    private val labAnalytes: List<LabAnalyteFfi> = LabAnalyteFfi.values().toList()
    private val deadSpacePresets: List<SyringeDeadSpacePresetFfi> =
        SyringeDeadSpacePresetFfi.values().toList()
    private val esterOptions: List<HormoneEsterFfi?> =
        listOf<HormoneEsterFfi?>(null) + HormoneEsterFfi.values().toList()
    private val pkChoices: List<PkPresetChoice> = PK_PRESET_CHOICES

    override fun attachBaseContext(newBase: Context) {
        if (!BuildConfig.DEBUG) {
            super.attachBaseContext(newBase)
            return
        }
        val overrides = debugQaOverrides
        val config = Configuration(newBase.resources.configuration)
        var changed = false
        overrides.rtlLocale?.let { tag ->
            val locale = Locale.forLanguageTag(tag)
            config.setLocale(locale)
            config.setLayoutDirection(locale)
            changed = true
        }
        overrides.nightMode?.let { night ->
            val mask = Configuration.UI_MODE_NIGHT_MASK
            config.uiMode = (config.uiMode and mask.inv()) or
                if (night) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
            changed = true
        }
        if (changed) {
            super.attachBaseContext(newBase.createConfigurationContext(config))
        } else {
            super.attachBaseContext(newBase)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        if (BuildConfig.DEBUG) {
            val requested = parseDebugQaOverrides(
                debugExtraString(debugExtra(EXTRA_DEBUG_LOCALE)),
                debugExtraString(debugExtra(EXTRA_DEBUG_NIGHT)),
            ) ?: DebugQaOverrides(rtlLocale = null, nightMode = null)
            if (requested != debugQaOverrides) {
                debugQaOverrides = requested
                recreate()
                return
            }
            benchmarkRequested = debugExtraBoolean(debugExtra(EXTRA_DEBUG_BENCHMARK))
            benchmarkRunsRequested = debugExtraString(debugExtra(EXTRA_DEBUG_BENCHMARK_RUNS))
                ?.trim()?.toIntOrNull() ?: SearchBenchmark.DEFAULT_RUNS_PER_QUERY
        }

        // Privacy hardening: block screenshots/screen recording for release
        // screens; debug QA screenshot capture requires an explicit debug-only
        // hook extra that is compiled out of release builds.
        val allowDebugScreenshots = BuildConfig.DEBUG &&
            debugExtraBoolean(debugExtra(EXTRA_DEBUG_ALLOW_SCREENSHOTS))
        enforceFlagSecure = shouldEnforceFlagSecure(BuildConfig.DEBUG, allowDebugScreenshots)
        if (enforceFlagSecure) {
            window.setFlags(
                WindowManager.LayoutParams.FLAG_SECURE,
                WindowManager.LayoutParams.FLAG_SECURE,
            )
        }
        setContentView(R.layout.activity_main)
        bindViews()
        hardenImeOptions(window.decorView)
        configureRagAvailability()
        configureSpinners()
        configureHelpPanels()
        configureListeners()
        selectMainTab(MainTab.SEARCH)
        selectCalculatorTab(CalculatorTab.LAB)
        updateImportFileStatus()
        updateButtons()
        loadInitialPack()
    }

    override fun onDestroy() {
        uiScope.cancel()
        try {
            kb?.close()
        } catch (_: Exception) {
            // Process/activity teardown must not crash on already-freed handles.
        }
        kb = null
        super.onDestroy()
    }

    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        when (requestCode) {
            REQUEST_PICK_PACK -> pendingPackUri = uri
            REQUEST_PICK_MANIFEST -> pendingManifestUri = uri
            else -> return
        }
        updateImportFileStatus()
    }

    private fun bindViews() {
        contentScroll = findViewById(R.id.content_scroll)
        textAppTagline = findViewById(R.id.text_app_tagline)
        navTabSearch = findViewById(R.id.nav_tab_search)
        navTabCalculators = findViewById(R.id.nav_tab_calculators)
        navTabPack = findViewById(R.id.nav_tab_pack)
        tabPanelSearch = findViewById(R.id.tab_panel_search)
        tabPanelCalculators = findViewById(R.id.tab_panel_calculators)
        tabPanelPack = findViewById(R.id.tab_panel_pack)

        subtabCalcLab = findViewById(R.id.subtab_calc_lab)
        subtabCalcVolume = findViewById(R.id.subtab_calc_volume)
        subtabCalcPk = findViewById(R.id.subtab_calc_pk)
        sectionLab = findViewById(R.id.section_lab)
        sectionVolume = findViewById(R.id.section_volume)
        sectionPk = findViewById(R.id.section_pk)

        buttonHelpLab = findViewById(R.id.button_help_lab)
        textHelpLab = findViewById(R.id.text_help_lab)
        buttonHelpVolume = findViewById(R.id.button_help_volume)
        textHelpVolume = findViewById(R.id.text_help_volume)
        buttonHelpPk = findViewById(R.id.button_help_pk)
        textHelpPk = findViewById(R.id.text_help_pk)
        buttonHelpPack = findViewById(R.id.button_help_pack)
        textHelpPack = findViewById(R.id.text_help_pack)

        inputQuery = findViewById(R.id.input_query)
        spinnerJurisdiction = findViewById(R.id.spinner_jurisdiction)
        spinnerLanguage = findViewById(R.id.spinner_language)
        layoutRagControls = findViewById(R.id.layout_rag_controls)
        checkboxEnableRag = findViewById(R.id.checkbox_enable_rag)
        layoutRagInputs = findViewById(R.id.layout_rag_inputs)
        inputRagEndpoint = findViewById(R.id.input_rag_endpoint)
        inputRagModel = findViewById(R.id.input_rag_model)
        inputRagToken = findViewById(R.id.input_rag_token)
        buttonSearch = findViewById(R.id.button_search)
        textSearchStatus = findViewById(R.id.text_search_status)
        cardRagSummary = findViewById(R.id.card_rag_summary)
        textRagBadge = findViewById(R.id.text_rag_badge)
        textRagBody = findViewById(R.id.text_rag_body)
        textRagCitations = findViewById(R.id.text_rag_citations)
        searchResultsContainer = findViewById(R.id.search_results_container)

        spinnerLabAnalyte = findViewById(R.id.spinner_lab_analyte)
        spinnerLabFrom = findViewById(R.id.spinner_lab_from)
        spinnerLabTo = findViewById(R.id.spinner_lab_to)
        buttonLabSwap = findViewById(R.id.button_lab_swap)
        inputLabValue = findViewById(R.id.input_lab_value)
        buttonLabConvert = findViewById(R.id.button_lab_convert)
        textLabResult = findViewById(R.id.text_lab_result)

        inputDoseMg = findViewById(R.id.input_dose_mg)
        inputConcentrationMgMl = findViewById(R.id.input_concentration_mg_ml)
        spinnerDeadSpace = findViewById(R.id.spinner_dead_space)
        spinnerEster = findViewById(R.id.spinner_ester)
        buttonVolume = findViewById(R.id.button_volume)
        textVolumeResult = findViewById(R.id.text_volume_result)
        textVolumeAlert = findViewById(R.id.text_volume_alert)

        spinnerPkPreset = findViewById(R.id.spinner_pk_preset)
        inputPkDoseMg = findViewById(R.id.input_pk_dose_mg)
        inputPkIntervalDays = findViewById(R.id.input_pk_interval_days)
        checkboxPkSteadyState = findViewById(R.id.checkbox_pk_steady_state)
        buttonPk = findViewById(R.id.button_pk)
        pkCurveView = findViewById(R.id.view_pk_curve)
        textPkResult = findViewById(R.id.text_pk_result)
        buttonPkToggleTable = findViewById(R.id.button_pk_toggle_table)
        textPkTable = findViewById(R.id.text_pk_table)

        textPackInfo = findViewById(R.id.text_pack_info)
        buttonPickPack = findViewById(R.id.button_pick_pack)
        buttonPickManifest = findViewById(R.id.button_pick_manifest)
        textImportFiles = findViewById(R.id.text_import_files)
        buttonImportPack = findViewById(R.id.button_import_pack)
        textImportStatus = findViewById(R.id.text_import_status)
        buttonEmergency = findViewById(R.id.button_emergency)
    }

    private fun debugExtra(key: String): Any? {
        val extras = intent?.extras ?: return null
        @Suppress("DEPRECATION")
        return if (extras.containsKey(key)) extras.get(key) else null
    }

    private fun hardenImeOptions(view: View) {
        if (view is EditText) {
            view.imeOptions = view.imeOptions or
                EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
            view.isSaveEnabled = false
        } else if (view is CheckBox) {
            view.isSaveEnabled = false
        }
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) {
                hardenImeOptions(view.getChildAt(index))
            }
        }
    }

    private fun configureSpinners() {
        setSpinnerItems(
            spinnerJurisdiction,
            listOf(getString(R.string.filter_all), "GLOBAL", "TR"),
        )
        setSpinnerItems(
            spinnerLanguage,
            listOf(getString(R.string.filter_all), "en", "tr", "kmr", "ar"),
        )
        setSpinnerItems(spinnerLabAnalyte, labAnalytes.map { labAnalyteLabel(this, it) })
        setSpinnerItems(spinnerLabFrom, emptyList())
        setSpinnerItems(spinnerLabTo, emptyList())
        setSpinnerItems(spinnerDeadSpace, deadSpacePresets.map { deadSpaceLabel(this, it) })
        setSpinnerItems(spinnerEster, esterOptions.map { esterSpinnerLabel(this, it) })
        setSpinnerItems(spinnerPkPreset, pkChoices.map { pkPresetChoiceLabel(this, it) })
    }

    private fun setSpinnerItems(spinner: Spinner, labels: List<String>) {
        val adapter = ArrayAdapter(
            this,
            android.R.layout.simple_spinner_item,
            labels,
        ).apply {
            setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item)
        }
        spinner.adapter = adapter
    }

    private fun configureRagAvailability() {
        val nativeRagCompiled = try {
            sirkafIsRagHttpsCompiled()
        } catch (_: Throwable) {
            false
        }
        ragAvailable = shouldShowRagControls(BuildConfig.RAG_HTTPS_ENABLED, nativeRagCompiled)
        ragConsented = false
        checkboxEnableRag.isChecked = false
        layoutRagInputs.visibility = View.GONE
        cardRagSummary.visibility = View.GONE
        if (ragAvailable) {
            textAppTagline.text = getString(R.string.app_tagline_standard)
            layoutRagControls.visibility = View.VISIBLE
        } else {
            textAppTagline.text = getString(R.string.app_tagline)
            layoutRagControls.visibility = View.GONE
        }
    }

    private fun configureHelpPanels() {
        textHelpLab.text = renderMarkdown(this, getString(R.string.help_lab_body))
        textHelpVolume.text = renderMarkdown(this, getString(R.string.help_volume_body))
        textHelpPk.text = renderMarkdown(this, getString(R.string.help_pk_body))
        textHelpPack.text = renderMarkdown(this, getString(R.string.help_pack_body))
        pkCurveView.setLegendLabels(
            medianLabel = getString(R.string.pk_legend_median),
            bandLabel = getString(R.string.pk_legend_band),
            unitLabel = "pg/mL",
        )
    }

    private fun toggleHelpPanel(
        button: Button,
        body: TextView,
        showLabelRes: Int,
        hideLabelRes: Int,
    ) {
        val nextVisible = body.visibility != View.VISIBLE
        body.visibility = if (nextVisible) View.VISIBLE else View.GONE
        button.text = getString(if (nextVisible) hideLabelRes else showLabelRes)
    }

    private fun applyTabStyle(button: Button, selected: Boolean) {
        button.isSelected = selected
        button.setBackgroundResource(
            if (selected) R.drawable.bg_tab_selected else R.drawable.bg_tab_unselected,
        )
        button.setTextColor(
            getColor(if (selected) R.color.sirkaf_on_accent else R.color.sirkaf_on_surface),
        )
    }

    private fun selectMainTab(tab: MainTab) {
        activeMainTab = tab
        tabPanelSearch.visibility = if (tab == MainTab.SEARCH) View.VISIBLE else View.GONE
        tabPanelCalculators.visibility = if (tab == MainTab.CALCULATORS) View.VISIBLE else View.GONE
        tabPanelPack.visibility = if (tab == MainTab.PACK) View.VISIBLE else View.GONE

        applyTabStyle(navTabSearch, tab == MainTab.SEARCH)
        applyTabStyle(navTabCalculators, tab == MainTab.CALCULATORS)
        applyTabStyle(navTabPack, tab == MainTab.PACK)
        contentScroll.scrollTo(0, 0)
    }

    private fun selectCalculatorTab(tab: CalculatorTab) {
        activeCalculatorTab = tab
        sectionLab.visibility = if (tab == CalculatorTab.LAB) View.VISIBLE else View.GONE
        sectionVolume.visibility = if (tab == CalculatorTab.VOLUME) View.VISIBLE else View.GONE
        sectionPk.visibility = if (tab == CalculatorTab.PK) View.VISIBLE else View.GONE

        applyTabStyle(subtabCalcLab, tab == CalculatorTab.LAB)
        applyTabStyle(subtabCalcVolume, tab == CalculatorTab.VOLUME)
        applyTabStyle(subtabCalcPk, tab == CalculatorTab.PK)
        contentScroll.scrollTo(0, 0)
    }

    private fun configureListeners() {
        navTabSearch.setOnClickListener { selectMainTab(MainTab.SEARCH) }
        navTabCalculators.setOnClickListener { selectMainTab(MainTab.CALCULATORS) }
        navTabPack.setOnClickListener { selectMainTab(MainTab.PACK) }

        subtabCalcLab.setOnClickListener { selectCalculatorTab(CalculatorTab.LAB) }
        subtabCalcVolume.setOnClickListener { selectCalculatorTab(CalculatorTab.VOLUME) }
        subtabCalcPk.setOnClickListener { selectCalculatorTab(CalculatorTab.PK) }

        buttonHelpLab.setOnClickListener {
            toggleHelpPanel(buttonHelpLab, textHelpLab, R.string.help_show, R.string.help_hide)
        }
        buttonHelpVolume.setOnClickListener {
            toggleHelpPanel(
                buttonHelpVolume,
                textHelpVolume,
                R.string.help_show,
                R.string.help_hide,
            )
        }
        buttonHelpPk.setOnClickListener {
            toggleHelpPanel(buttonHelpPk, textHelpPk, R.string.help_pk_show, R.string.help_pk_hide)
        }
        buttonHelpPack.setOnClickListener {
            toggleHelpPanel(buttonHelpPack, textHelpPack, R.string.help_show, R.string.help_hide)
        }

        buttonEmergency.setOnClickListener { showEmergencyDialog(null) }
        checkboxEnableRag.setOnClickListener {
            if (!ragAvailable) {
                checkboxEnableRag.isChecked = false
                return@setOnClickListener
            }
            if (checkboxEnableRag.isChecked) {
                // Keep unchecked until the user explicitly accepts the consent dialog.
                checkboxEnableRag.isChecked = false
                showRagConsentDialog()
            } else {
                ragConsented = false
                layoutRagInputs.visibility = View.GONE
                cardRagSummary.visibility = View.GONE
            }
        }
        buttonSearch.setOnClickListener { runSearch() }
        inputQuery.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_SEARCH) {
                runSearch()
                true
            } else {
                false
            }
        }
        spinnerLabAnalyte.setOnItemSelectedListener(
            object : android.widget.AdapterView.OnItemSelectedListener {
                override fun onItemSelected(
                    parent: android.widget.AdapterView<*>?,
                    view: View?,
                    position: Int,
                    id: Long,
                ) {
                    refreshLabUnits()
                }

                override fun onNothingSelected(parent: android.widget.AdapterView<*>?) = Unit
            },
        )
        buttonLabSwap.setOnClickListener {
            val swapped = swappedIndices(
                spinnerLabFrom.selectedItemPosition,
                spinnerLabTo.selectedItemPosition,
                labCurrentUnits.size,
            ) ?: return@setOnClickListener
            spinnerLabFrom.setSelection(swapped.first)
            spinnerLabTo.setSelection(swapped.second)
        }
        buttonLabConvert.setOnClickListener { runLabConversion() }
        buttonVolume.setOnClickListener { runVolumeCalculation() }
        buttonPk.setOnClickListener { runPkEvaluation() }
        buttonPkToggleTable.setOnClickListener {
            pkTableExpanded = !pkTableExpanded
            updatePkTableVisibility()
        }
        buttonPickPack.setOnClickListener { launchDocumentPicker(REQUEST_PICK_PACK) }
        buttonPickManifest.setOnClickListener { launchDocumentPicker(REQUEST_PICK_MANIFEST) }
        buttonImportPack.setOnClickListener { runPackImport() }
        refreshLabUnits()
    }

    private fun updateButtons() {
        buttonSearch.isEnabled = packReady && !packBusy
        buttonPickPack.isEnabled = !packBusy
        buttonPickManifest.isEnabled = !packBusy
        buttonImportPack.isEnabled = !packBusy
        buttonLabSwap.isEnabled = labUnitsReady && labCurrentUnits.size > 1 && !labBusy
        buttonLabConvert.isEnabled = labUnitsReady && !labBusy
        buttonVolume.isEnabled = !volumeBusy
        buttonPk.isEnabled = !pkBusy
    }

    private fun loadInitialPack() {
        uiScope.launch {
            try {
                val loaded = withContext(Dispatchers.IO) { openPreferredPack() }
                val previous = kb
                kb = loaded.handle
                kbInfo = loaded.info
                activeFromImport = loaded.imported
                packReady = true
                try {
                    previous?.close()
                } catch (_: Exception) {
                    // Replacing an already closed handle is harmless.
                }
                updatePackInfoText()
                maybeRunSearchBenchmark()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                packReady = false
                textPackInfo.text = getString(R.string.pack_open_failed, describeError(e))
            } finally {
                packBusy = false
                updateButtons()
            }
        }
    }

    /**
     * Debug-build-only FTS5 benchmark (AGENTS.md §4.1 legacy gates): runs the
     * predefined non-PHI query suite against the freshly opened pack and
     * reports P50/P95/max to logcat under the `SirkafBenchmark` tag. Compiled
     * out of release builds via `BuildConfig.DEBUG`.
     */
    private fun maybeRunSearchBenchmark() {
        if (!benchmarkRequested || benchmarkStarted) return
        benchmarkStarted = true
        val handle = kb ?: return
        val runs = benchmarkRunsRequested
        packBusy = true
        updateButtons()
        textSearchStatus.text = getString(R.string.benchmark_running)
        uiScope.launch {
            try {
                val report = withContext(Dispatchers.IO) {
                    val systemTodayUtc = LocalDate.now(ZoneOffset.UTC).toString()
                    val todayUtc = resolveTodayUtc(
                        systemTodayUtc,
                        BuildConfig.DEBUG,
                        debugExtraString(debugExtra(EXTRA_DEBUG_TODAY)),
                    )
                    SearchBenchmark.run(handle, todayUtc, runs)
                }
                report.logToLogcat()
                textSearchStatus.text = getString(
                    R.string.benchmark_result_format,
                    report.p50AllMs ?: Double.NaN,
                    report.p95AllMs ?: Double.NaN,
                    report.totalSamples.toDouble(),
                )
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                textSearchStatus.text = getString(R.string.search_failed, describeError(e))
            } finally {
                packBusy = false
                updateButtons()
            }
        }
    }

    private fun openPreferredPack(): LoadedPack {
        val kbDir = File(filesDir, "kb")
        if (!kbDir.isDirectory && !kbDir.mkdirs()) {
            throw IOException("Unable to create the local knowledge-pack directory")
        }
        val active = File(kbDir, ACTIVE_PACK_FILENAME)
        if (active.isFile) {
            val handle = SirkafOfflineKb.open(active.absolutePath)
            return LoadedPack(handle, handle.info(), imported = true)
        }
        val seed = File(kbDir, SEED_PACK_FILENAME)
        if (!seed.isFile) {
            val temp = File(kbDir, "$SEED_PACK_FILENAME.tmp")
            assets.open(SEED_PACK_FILENAME).use { input ->
                temp.outputStream().use { output -> input.copyTo(output) }
            }
            if (seed.exists()) seed.delete()
            if (!temp.renameTo(seed)) {
                temp.delete()
                throw IOException("Unable to stage the bundled seed pack")
            }
        }
        val handle = SirkafOfflineKb.open(seed.absolutePath)
        return LoadedPack(handle, handle.info(), imported = false)
    }

    private fun updatePackInfoText() {
        val info = kbInfo ?: return
        val source = getString(
            if (activeFromImport) R.string.pack_source_imported else R.string.pack_source_seed,
        )
        textPackInfo.text = getString(
            R.string.pack_info_format,
            source,
            info.packVersion.toLong(),
            info.schemaVersion.toLong(),
            info.createdUtc,
            info.docCount.toLong(),
        )
    }

    private fun runSearch() {
        val query = inputQuery.text.toString().trim()
        if (query.isEmpty()) {
            textSearchStatus.text = getString(R.string.search_enter_term)
            return
        }
        val handle = kb
        if (handle == null || !packReady) {
            textSearchStatus.text = getString(R.string.search_pack_not_ready)
            return
        }
        val jurisdiction = jurisdictionFilterAt(spinnerJurisdiction.selectedItemPosition)
        val language = languageFilterAt(spinnerLanguage.selectedItemPosition)
        val localeHint = language ?: Locale.getDefault().language
        val ragCfg = if (ragAvailable && ragConsented && checkboxEnableRag.isChecked) {
            val endpoint = inputRagEndpoint.text.toString().trim()
            val model = inputRagModel.text.toString().trim()
            val token = inputRagToken.text.toString().trim().takeIf { it.isNotEmpty() }
            RagRequestConfigFfi(
                endpointUrl = endpoint,
                model = model,
                bearerToken = token,
                userConsented = true,
            )
        } else {
            null
        }
        packBusy = true
        updateButtons()
        textSearchStatus.text = getString(R.string.search_in_progress)
        cardRagSummary.visibility = View.GONE
        searchResultsContainer.removeAllViews()
        uiScope.launch {
            try {
                val response = withContext(Dispatchers.IO) {
                    val systemTodayUtc = LocalDate.now(ZoneOffset.UTC).toString()
                    val todayUtc = resolveTodayUtc(
                        systemTodayUtc,
                        BuildConfig.DEBUG,
                        debugExtraString(debugExtra(EXTRA_DEBUG_TODAY)),
                    )
                    handle.queryGuardedRag(
                        query,
                        todayUtc,
                        localeHint,
                        jurisdiction,
                        language,
                        SEARCH_RESULT_LIMIT,
                        ragCfg,
                    )
                }
                when (response) {
                    is GuardedQueryResponseFfi.EmergencyIntercepted -> {
                        cardRagSummary.visibility = View.GONE
                        textSearchStatus.text = getString(R.string.search_emergency_paused)
                        showEmergencyDialog(response.category)
                    }
                    is GuardedQueryResponseFfi.Answered -> {
                        renderRagSummary(response.ragSummary)
                        renderSearchHits(response.hits)
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                cardRagSummary.visibility = View.GONE
                textSearchStatus.text = getString(R.string.search_failed, describeError(e))
            } finally {
                packBusy = false
                updateButtons()
            }
        }
    }

    private fun renderRagSummary(outcome: RagSummaryOutcomeFfi) {
        when (outcome) {
            is RagSummaryOutcomeFfi.NotRequested -> {
                cardRagSummary.visibility = View.GONE
            }
            is RagSummaryOutcomeFfi.VerifiedSummary -> {
                cardRagSummary.setBackgroundResource(R.drawable.bg_result_box)
                textRagBadge.setTextColor(getColor(R.color.sirkaf_accent))
                textRagBadge.text = getString(R.string.rag_badge_verified)
                textRagBody.text = renderMarkdown(this, outcome.text)
                if (outcome.citedDocIds.isNotEmpty()) {
                    textRagCitations.text = getString(
                        R.string.rag_citations_format,
                        outcome.citedDocIds.joinToString(", "),
                    )
                    textRagCitations.visibility = View.VISIBLE
                } else {
                    textRagCitations.visibility = View.GONE
                }
                cardRagSummary.visibility = View.VISIBLE
            }
            is RagSummaryOutcomeFfi.FallbackToVerbatim -> {
                cardRagSummary.setBackgroundResource(R.drawable.bg_amber_banner)
                textRagBadge.setTextColor(getColor(R.color.sirkaf_amber_fg))
                textRagBadge.text = getString(R.string.rag_badge_fallback)
                textRagBody.text = describeRagFallback(outcome.reason)
                textRagCitations.visibility = View.GONE
                cardRagSummary.visibility = View.VISIBLE
            }
        }
    }

    private fun describeRagFallback(reason: RagFallbackReasonFfi): String = when (reason) {
        is RagFallbackReasonFfi.NotCompiled -> getString(R.string.rag_fallback_not_compiled)
        is RagFallbackReasonFfi.ConsentRequired -> getString(R.string.rag_fallback_consent)
        is RagFallbackReasonFfi.InvalidEndpoint ->
            getString(R.string.rag_fallback_invalid_endpoint, reason.detail)
        is RagFallbackReasonFfi.NoFreshPassages -> getString(R.string.rag_fallback_no_fresh)
        is RagFallbackReasonFfi.LowRetrievalConfidence ->
            getString(R.string.rag_fallback_low_confidence)
        is RagFallbackReasonFfi.TransportError ->
            getString(R.string.rag_fallback_transport, reason.detail)
        is RagFallbackReasonFfi.ResponseTooLarge -> getString(R.string.rag_fallback_too_large)
        is RagFallbackReasonFfi.MalformedResponse -> getString(R.string.rag_fallback_malformed)
        is RagFallbackReasonFfi.VerificationFailed ->
            getString(R.string.rag_fallback_verification, reason.detail)
    }

    private fun renderSearchHits(hits: List<SearchHitFfi>) {
        searchResultsContainer.removeAllViews()
        if (hits.isEmpty()) {
            textSearchStatus.text = getString(R.string.search_no_results)
            return
        }
        textSearchStatus.text = getString(R.string.search_result_count, hits.size)
        for (hit in hits) {
            val card = layoutInflater.inflate(
                R.layout.item_search_hit,
                searchResultsContainer,
                false,
            )
            populateHitCard(card, hit)
            searchResultsContainer.addView(card)
        }
    }

    private fun showRagConsentDialog() {
        val dialog = AlertDialog.Builder(this)
            .setTitle(R.string.rag_consent_title)
            .setMessage(R.string.rag_consent_message)
            .setNegativeButton(R.string.rag_consent_cancel) { _, _ ->
                ragConsented = false
                checkboxEnableRag.isChecked = false
                layoutRagInputs.visibility = View.GONE
            }
            .setPositiveButton(R.string.rag_consent_accept) { _, _ ->
                ragConsented = true
                checkboxEnableRag.isChecked = true
                layoutRagInputs.visibility = View.VISIBLE
            }
            .setOnCancelListener {
                ragConsented = false
                checkboxEnableRag.isChecked = false
                layoutRagInputs.visibility = View.GONE
            }
            .create()
        if (enforceFlagSecure) {
            dialog.window?.setFlags(
                WindowManager.LayoutParams.FLAG_SECURE,
                WindowManager.LayoutParams.FLAG_SECURE,
            )
        }
        dialog.show()
    }

    private fun populateHitCard(card: View, hit: SearchHitFfi) {
        card.findViewById<TextView>(R.id.hit_title).text = hit.title
        card.findViewById<TextView>(R.id.hit_body).text =
            renderMarkdown(this, hit.body, duplicateTitle = hit.title)
        val metadata = searchHitMetadata(
            hit,
            getString(R.string.yes),
            getString(R.string.no),
        )
        card.findViewById<TextView>(R.id.hit_metadata).text = getString(
            R.string.hit_metadata_compact,
            evidenceTierLabel(this, metadata.evidenceTier),
            contentModeLabel(this, metadata.contentMode),
            metadata.jurisdiction,
            metadata.language.uppercase(Locale.US),
            metadata.lastVerified,
            metadata.license,
        )
        card.findViewById<TextView>(R.id.hit_citation).text =
            getString(R.string.hit_citation_format, hit.sourceCitation)
        card.findViewById<TextView>(R.id.hit_url).text =
            getString(R.string.hit_url_format, hit.sourceUrl)

        val banner = card.findViewById<TextView>(R.id.hit_ttl_banner)
        val spec = ttlBannerSpec(hit.ttlStatus)
        if (spec == null) {
            banner.visibility = View.GONE
        } else {
            banner.visibility = View.VISIBLE
            banner.text = when (spec.kind) {
                TtlBannerKind.EXPIRED ->
                    getString(R.string.banner_expired, spec.days.toLong())
                TtlBannerKind.CLOCK_SKEW ->
                    getString(R.string.banner_clock_skew, spec.days.toLong())
            }
        }
    }

    private fun refreshLabUnits() {
        val analyte = labAnalytes.getOrNull(spinnerLabAnalyte.selectedItemPosition) ?: return
        labUnitsJob?.cancel()
        labUnitsReady = false
        labCurrentUnits = emptyList()
        updateButtons()
        labUnitsJob = uiScope.launch {
            try {
                val units = withContext(Dispatchers.IO) { supportedUnitsForAnalyte(analyte) }
                val selected = labAnalytes.getOrNull(spinnerLabAnalyte.selectedItemPosition)
                if (selected != analyte) return@launch
                labCurrentUnits = units
                val labels = units.map(::labUnitLabel)
                setSpinnerItems(spinnerLabFrom, labels)
                setSpinnerItems(spinnerLabTo, labels)
                spinnerLabFrom.setSelection(0)
                spinnerLabTo.setSelection(if (units.size > 1) 1 else 0)
                labUnitsReady = true
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                labUnitsReady = false
                showResultBox(textLabResult, getString(R.string.calc_error, describeError(e)))
            } finally {
                updateButtons()
            }
        }
    }

    private fun runLabConversion() {
        val analyte = labAnalytes.getOrNull(spinnerLabAnalyte.selectedItemPosition) ?: return
        val value = parseDecimalInput(inputLabValue.text.toString())
        if (value == null) {
            showResultBox(textLabResult, getString(R.string.calc_invalid_number))
            return
        }
        val fromUnit = labCurrentUnits.getOrNull(spinnerLabFrom.selectedItemPosition)
        val toUnit = labCurrentUnits.getOrNull(spinnerLabTo.selectedItemPosition)
        if (fromUnit == null || toUnit == null) {
            showResultBox(textLabResult, getString(R.string.calc_units_not_ready))
            return
        }
        labBusy = true
        updateButtons()
        showResultBox(textLabResult, getString(R.string.calc_working))
        uiScope.launch {
            try {
                val result = withContext(Dispatchers.IO) {
                    convertLabValue(analyte, value, fromUnit, toUnit)
                }
                val fromText = formatCompactDecimal(value, 4)
                val toText = formatCompactDecimal(result.value, 4)
                val toUnitStr = labUnitLabel(result.toUnit)
                val fromUnitStr = labUnitLabel(result.fromUnit)
                val builder = SpannableStringBuilder()
                appendHeadlineLine(builder, "$toText $toUnitStr")
                appendMutedLine(
                    builder,
                    getString(R.string.lab_result_format, fromText, fromUnitStr, toText, toUnitStr),
                )
                if (result.sanityNotice == SanityNoticeFfi.EXTREME_VALUE_CHECK_UNIT) {
                    appendNoticeLine(builder, getString(R.string.lab_sanity_notice), isWarning = true)
                }
                if (result.assayCalibrationDependent) {
                    appendNoticeLine(builder, getString(R.string.lab_assay_notice), isWarning = false)
                }
                showResultBox(textLabResult, builder)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                showResultBox(textLabResult, getString(R.string.calc_error, describeError(e)))
            } finally {
                labBusy = false
                updateButtons()
            }
        }
    }

    private fun runVolumeCalculation() {
        val doseMg = parseDecimalInput(inputDoseMg.text.toString())
        val concentration = parseDecimalInput(inputConcentrationMgMl.text.toString())
        if (doseMg == null || concentration == null) {
            textVolumeAlert.visibility = View.GONE
            showResultBox(textVolumeResult, getString(R.string.calc_invalid_number))
            return
        }
        val preset = deadSpacePresets.getOrNull(spinnerDeadSpace.selectedItemPosition) ?: return
        val ester = esterOptions.getOrNull(spinnerEster.selectedItemPosition)
        volumeBusy = true
        updateButtons()
        showResultBox(textVolumeResult, getString(R.string.calc_working))
        textVolumeAlert.visibility = View.GONE
        uiScope.launch {
            try {
                val outcome = withContext(Dispatchers.IO) {
                    val deadSpaceMl = syringeDeadSpaceMl(preset)
                    val volume = computeInjectionVolume(doseMg, concentration, deadSpaceMl, ester)
                    val esterInfo = ester?.let { hormoneEsterInfo(it) }
                    VolumeOutcome(deadSpaceMl, volume, esterInfo)
                }
                val builder = SpannableStringBuilder()
                appendHeadlineLine(
                    builder,
                    getString(
                        R.string.volume_result_draw,
                        formatCompactDecimal(outcome.volume.drawVolumeMl, 3),
                    ),
                )
                appendBodyLine(
                    builder,
                    getString(
                        R.string.volume_result_total,
                        formatCompactDecimal(outcome.deadSpaceMl, 3),
                        formatCompactDecimal(outcome.volume.totalVialConsumptionMl, 3),
                    ),
                )
                outcome.volume.activeHormoneEquivalentMg?.let { activeMg ->
                    appendBodyLine(
                        builder,
                        getString(
                            R.string.volume_result_active,
                            formatCompactDecimal(activeMg, 3),
                        ),
                    )
                }
                val esterInfo = outcome.esterInfo
                if (ester != null && esterInfo != null) {
                    appendMutedLine(
                        builder,
                        getString(
                            R.string.volume_result_ester,
                            esterSpinnerLabel(this@MainActivity, ester),
                            formatCompactDecimal(esterInfo.molarMassGPerMol, 2),
                            formatCompactDecimal(esterInfo.parentMolarMassGPerMol, 2),
                            formatCompactDecimal(esterInfo.activeMassFraction * 100.0, 1),
                        ),
                    )
                }
                showResultBox(textVolumeResult, builder)
                val alertRes = when (outcome.volume.alert) {
                    TypoGuardAlertFfi.NONE -> null
                    TypoGuardAlertFfi.POSSIBLE_TENFOLD_DECIMAL_ERROR ->
                        R.string.volume_alert_tenfold
                    TypoGuardAlertFfi.HIGH_INJECTION_VOLUME_REVIEW ->
                        R.string.volume_alert_high_volume
                }
                if (alertRes == null) {
                    textVolumeAlert.visibility = View.GONE
                } else {
                    textVolumeAlert.text = getString(alertRes)
                    textVolumeAlert.visibility = View.VISIBLE
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                textVolumeAlert.visibility = View.GONE
                showResultBox(textVolumeResult, getString(R.string.calc_error, describeError(e)))
            } finally {
                volumeBusy = false
                updateButtons()
            }
        }
    }

    private data class VolumeOutcome(
        val deadSpaceMl: Double,
        val volume: uniffi.sirkaf.VolumeResultFfi,
        val esterInfo: uniffi.sirkaf.HormoneEsterInfoFfi?,
    )

    private fun runPkEvaluation() {
        val doseMg = parseDecimalInput(inputPkDoseMg.text.toString())
        val intervalDays = parseDecimalInput(inputPkIntervalDays.text.toString())
        if (doseMg == null || intervalDays == null) {
            clearPkOutputs()
            showResultBox(textPkResult, getString(R.string.calc_invalid_number))
            return
        }
        val choice = pkChoices.getOrNull(spinnerPkPreset.selectedItemPosition) ?: return
        val steadyState = checkboxPkSteadyState.isChecked
        val sampleTimes = pkSampleTimes(intervalDays)
        pkBusy = true
        updateButtons()
        clearPkOutputs()
        showResultBox(textPkResult, getString(R.string.calc_working))
        uiScope.launch {
            try {
                val curve = withContext(Dispatchers.IO) {
                    when (choice) {
                        is PkPresetChoice.Estradiol -> evaluateEstradiolPkPreset(
                            choice.preset,
                            doseMg,
                            intervalDays,
                            sampleTimes,
                            steadyState,
                        )
                        is PkPresetChoice.Testosterone -> {
                            // SI nmol/L -> display ng/dL: the conversion factor
                            // comes from the verified Rust lab converter, so no
                            // magic clinical constant lives in Kotlin.
                            val nmolPerLToNgPerDl = convertLabValue(
                                LabAnalyteFfi.TESTOSTERONE,
                                1.0,
                                LabUnitFfi.NMOL_PER_L,
                                LabUnitFfi.NG_PER_DL,
                            ).value
                            scalePkCurveConcentrations(
                                evaluateTestosteronePkPreset(
                                    choice.preset,
                                    doseMg,
                                    intervalDays,
                                    sampleTimes,
                                    steadyState,
                                ),
                                nmolPerLToNgPerDl,
                            )
                        }
                    }
                }
                pkCurveView.setLegendLabels(
                    medianLabel = getString(R.string.pk_legend_median),
                    bandLabel = getString(R.string.pk_legend_band),
                    unitLabel = if (choice is PkPresetChoice.Testosterone) "ng/dL" else "pg/mL",
                )
                val summary = summarizePkCurve(curve.points)
                val builder = SpannableStringBuilder()
                if (summary == null) {
                    pkCurveView.setCurve(emptyList())
                    pkCurveView.visibility = View.GONE
                    pkTablePointCount = 0
                    pkTableExpanded = false
                    updatePkTableVisibility()
                    appendHeadlineLine(builder, getString(R.string.pk_no_points))
                } else {
                    pkCurveView.setCurve(curve.points)
                    pkCurveView.visibility = View.VISIBLE
                    appendHeadlineLine(
                        builder,
                        getString(
                            R.string.pk_summary_metrics,
                            formatCompactDecimal(curve.cycleMeanConcentration, 1),
                            formatCompactDecimal(summary.peakConcentration, 1),
                            formatCompactDecimal(summary.peakTimeDays, 2),
                            formatCompactDecimal(summary.troughConcentration, 1),
                        ),
                    )
                    appendMutedLine(
                        builder,
                        getString(
                            R.string.pk_summary_meta,
                            evidenceQualityLabel(this@MainActivity, curve.evidenceQuality),
                            formatCompactDecimal(curve.bandLowMultiplier, 2),
                            formatCompactDecimal(curve.bandHighMultiplier, 2),
                        ),
                    )
                    val tableLines = mutableListOf(getString(R.string.pk_table_header))
                    for (point in curve.points) {
                        tableLines += getString(
                            R.string.pk_point_format,
                            formatCompactDecimal(point.timeDays, 2),
                            formatCompactDecimal(point.medianConcentration, 1),
                            formatCompactDecimal(point.lowBandConcentration, 1),
                            formatCompactDecimal(point.highBandConcentration, 1),
                        )
                    }
                    textPkTable.text = tableLines.joinToString("\n")
                    pkTablePointCount = curve.points.size
                    pkTableExpanded = false
                    updatePkTableVisibility()
                }
                showResultBox(textPkResult, builder)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                clearPkOutputs()
                showResultBox(textPkResult, getString(R.string.calc_error, describeError(e)))
            } finally {
                pkBusy = false
                updateButtons()
            }
        }
    }

    private fun clearPkOutputs() {
        pkCurveView.setCurve(emptyList())
        pkCurveView.visibility = View.GONE
        pkTablePointCount = 0
        pkTableExpanded = false
        textPkTable.text = ""
        updatePkTableVisibility()
    }

    private fun updatePkTableVisibility() {
        if (pkTablePointCount <= 0) {
            buttonPkToggleTable.visibility = View.GONE
            textPkTable.visibility = View.GONE
            return
        }
        buttonPkToggleTable.visibility = View.VISIBLE
        if (pkTableExpanded) {
            buttonPkToggleTable.text = getString(R.string.pk_hide_table)
            textPkTable.visibility = View.VISIBLE
        } else {
            buttonPkToggleTable.text = getString(R.string.pk_show_table_count, pkTablePointCount)
            textPkTable.visibility = View.GONE
        }
    }

    private fun showResultBox(view: TextView, content: CharSequence) {
        view.text = content
        view.visibility = View.VISIBLE
    }

    private fun appendHeadlineLine(builder: SpannableStringBuilder, text: String) {
        if (builder.isNotEmpty()) builder.append("\n")
        val start = builder.length
        builder.append(text)
        builder.setSpan(StyleSpan(Typeface.BOLD), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        builder.setSpan(RelativeSizeSpan(1.12f), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    }

    private fun appendBodyLine(builder: SpannableStringBuilder, text: String) {
        if (builder.isNotEmpty()) builder.append("\n")
        builder.append(text)
    }

    private fun appendMutedLine(builder: SpannableStringBuilder, text: String) {
        if (builder.isNotEmpty()) builder.append("\n")
        val start = builder.length
        builder.append(text)
        builder.setSpan(
            ForegroundColorSpan(getColor(R.color.sirkaf_on_surface_muted)),
            start,
            builder.length,
            Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
        )
        builder.setSpan(RelativeSizeSpan(0.90f), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    }

    private fun appendNoticeLine(builder: SpannableStringBuilder, text: String, isWarning: Boolean) {
        if (builder.isNotEmpty()) builder.append("\n\n")
        val start = builder.length
        builder.append(text)
        val color = if (isWarning) R.color.sirkaf_amber_fg else R.color.sirkaf_on_surface_muted
        builder.setSpan(
            ForegroundColorSpan(getColor(color)),
            start,
            builder.length,
            Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
        )
        builder.setSpan(RelativeSizeSpan(0.88f), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    }

    @Suppress("DEPRECATION")
    private fun launchDocumentPicker(requestCode: Int) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        try {
            startActivityForResult(intent, requestCode)
        } catch (_: Exception) {
            textImportStatus.text = getString(R.string.picker_unavailable)
        }
    }

    private fun updateImportFileStatus() {
        if (pendingPackUri == null && pendingManifestUri == null) {
            textImportFiles.text = getString(R.string.import_files_none)
            return
        }
        val packName = pendingPackUri?.lastPathSegment
            ?: getString(R.string.import_not_selected)
        val manifestName = pendingManifestUri?.lastPathSegment
            ?: getString(R.string.import_not_selected)
        textImportFiles.text = getString(
            R.string.import_files_format,
            packName,
            manifestName,
        )
    }

    private fun runPackImport() {
        val packUri = pendingPackUri
        if (packUri == null) {
            textImportStatus.text = getString(R.string.import_missing_pack)
            return
        }
        val manifestUri = pendingManifestUri
        if (manifestUri == null) {
            textImportStatus.text = getString(R.string.import_missing_manifest)
            return
        }
        when (verifyingKeyProblem(BuildConfig.SIRKAF_KB_VERIFYING_KEY_HEX)) {
            VerifyingKeyProblem.MISSING -> {
                textImportStatus.text = getString(R.string.import_key_missing)
                return
            }
            VerifyingKeyProblem.INVALID -> {
                textImportStatus.text = getString(R.string.import_key_invalid)
                return
            }
            null -> Unit
        }
        val verifyingKeyHex = BuildConfig.SIRKAF_KB_VERIFYING_KEY_HEX.trim()
        val expectedActiveVersion = kbInfo?.packVersion
        packBusy = true
        updateButtons()
        textImportStatus.text = getString(R.string.import_in_progress)
        uiScope.launch {
            try {
                val imported = withContext(Dispatchers.IO) {
                    val stagingDir = File(cacheDir, "pack-import")
                    if (!stagingDir.isDirectory && !stagingDir.mkdirs()) {
                        throw IOException("Unable to create import staging directory")
                    }
                    val packTemp = File(stagingDir, "candidate.pack")
                    val manifestTemp = File(stagingDir, "candidate.manifest.json")
                    try {
                        copyUriToFile(packUri, packTemp, MAX_PACK_IMPORT_BYTES)
                        copyUriToFile(manifestUri, manifestTemp, MAX_MANIFEST_IMPORT_BYTES)
                        val destDir = File(filesDir, "kb")
                        if (!destDir.isDirectory && !destDir.mkdirs()) {
                            throw IOException("Unable to create knowledge-pack directory")
                        }
                        val info = importVerifiedPack(
                            packTemp.absolutePath,
                            manifestTemp.absolutePath,
                            verifyingKeyHex,
                            expectedActiveVersion,
                            destDir.absolutePath,
                            ACTIVE_PACK_FILENAME,
                        )
                        val opened = SirkafOfflineKb.open(
                            File(destDir, ACTIVE_PACK_FILENAME).absolutePath,
                        )
                        LoadedPack(opened, info, imported = true)
                    } finally {
                        packTemp.delete()
                        manifestTemp.delete()
                    }
                }
                val previous = kb
                kb = imported.handle
                kbInfo = imported.info
                activeFromImport = true
                packReady = true
                try {
                    previous?.close()
                } catch (_: Exception) {
                    // Old handle already gone.
                }
                pendingPackUri = null
                pendingManifestUri = null
                updateImportFileStatus()
                updatePackInfoText()
                textImportStatus.text = getString(
                    R.string.import_success,
                    imported.info.packVersion.toLong(),
                    imported.info.docCount.toLong(),
                )
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                textImportStatus.text = getString(R.string.import_failed, describeError(e))
            } finally {
                packBusy = false
                updateButtons()
            }
        }
    }

    private fun copyUriToFile(uri: Uri, target: File, maxBytes: Long) {
        val input = contentResolver.openInputStream(uri)
            ?: throw IOException("Unable to open the selected document")
        val withinBudget = input.use { source ->
            target.outputStream().use { destination -> copyUpTo(source, destination, maxBytes) }
        }
        if (!withinBudget) {
            throw IOException(getString(R.string.import_too_large))
        }
    }

    private fun showEmergencyDialog(category: RedFlagCategoryFfi?) {
        val base = getString(R.string.emergency_dialog_message)
        val noteRes = when (category) {
            null -> null
            RedFlagCategoryFfi.SELF_HARM_OR_SUICIDE_CRISIS ->
                R.string.emergency_note_self_harm
            RedFlagCategoryFfi.ACUTE_THROMBOEMBOLIC_OR_CARDIOPULMONARY ->
                R.string.emergency_note_cardiopulmonary
            RedFlagCategoryFfi.ACUTE_NEUROLOGIC_OR_VISION_LOSS ->
                R.string.emergency_note_neurologic
            RedFlagCategoryFfi.SEVERE_ALLERGIC_OR_ANAPHYLACTIC ->
                R.string.emergency_note_allergic
        }
        val message = if (noteRes == null) base else "$base\n\n${getString(noteRes)}"
        val dialog = AlertDialog.Builder(this)
            .setTitle(R.string.emergency_dialog_title)
            .setMessage(message)
            .setPositiveButton(R.string.close, null)
            .setNeutralButton(R.string.emergency_dial_112) { _, _ -> dialEmergency() }
            .create()
        if (enforceFlagSecure) {
            dialog.window?.setFlags(
                WindowManager.LayoutParams.FLAG_SECURE,
                WindowManager.LayoutParams.FLAG_SECURE,
            )
        }
        dialog.show()
    }

    private fun dialEmergency() {
        try {
            startActivity(Intent(Intent.ACTION_DIAL, Uri.parse("tel:112")))
        } catch (_: Exception) {
            Toast.makeText(
                this,
                R.string.emergency_dialer_unavailable,
                Toast.LENGTH_LONG,
            ).show()
        }
    }

    private fun describeError(error: Throwable): String = when (error) {
        is SirkafFfiException -> when (error) {
            is SirkafFfiException.InvalidInput -> error.detail
            is SirkafFfiException.VerificationFailed -> error.detail
            is SirkafFfiException.IoException -> error.detail
            is SirkafFfiException.Internal -> error.detail
        }
        else -> error.message ?: error.javaClass.simpleName
    }

    private data class LoadedPack(
        val handle: SirkafOfflineKb,
        val info: PackInfoFfi,
        val imported: Boolean,
    )

    companion object {
        private const val ACTIVE_PACK_FILENAME = "active.pack"
        private const val SEED_PACK_FILENAME = "seed.pack"
        private const val SEARCH_RESULT_LIMIT = 20u
        private const val REQUEST_PICK_PACK = 1001
        private const val REQUEST_PICK_MANIFEST = 1002

        // Kotlin-side mirror of sirkaf-core's import DoS guards
        // (MAX_PACK_IMPORT_BYTES / MAX_MANIFEST_IMPORT_BYTES): reject oversized
        // user-selected candidates during staging BEFORE the native layer's
        // fail-fast metadata checks.
        private const val MAX_PACK_IMPORT_BYTES = 64L * 1024 * 1024
        private const val MAX_MANIFEST_IMPORT_BYTES = 64L * 1024

        private const val EXTRA_DEBUG_LOCALE = "sirkaf_debug_locale"
        private const val EXTRA_DEBUG_NIGHT = "sirkaf_debug_night"
        private const val EXTRA_DEBUG_ALLOW_SCREENSHOTS = "sirkaf_debug_screenshots"
        private const val EXTRA_DEBUG_TODAY = "sirkaf_debug_today"
        private const val EXTRA_DEBUG_BENCHMARK = "sirkaf_debug_benchmark"
        private const val EXTRA_DEBUG_BENCHMARK_RUNS = "sirkaf_debug_benchmark_runs"

        @Volatile
        private var debugQaOverrides = DebugQaOverrides(rtlLocale = null, nightMode = null)
    }
}

private fun labAnalyteLabel(context: Context, analyte: LabAnalyteFfi): String =
    context.getString(
        when (analyte) {
            LabAnalyteFfi.ESTRADIOL -> R.string.analyte_estradiol
            LabAnalyteFfi.TESTOSTERONE -> R.string.analyte_testosterone
            LabAnalyteFfi.PROLACTIN -> R.string.analyte_prolactin
            LabAnalyteFfi.SHBG -> R.string.analyte_shbg
            LabAnalyteFfi.LH -> R.string.analyte_lh
            LabAnalyteFfi.FSH -> R.string.analyte_fsh
            LabAnalyteFfi.DHT -> R.string.analyte_dht
            LabAnalyteFfi.HEMATOCRIT -> R.string.analyte_hematocrit
            LabAnalyteFfi.HEMOGLOBIN -> R.string.analyte_hemoglobin
            LabAnalyteFfi.POTASSIUM -> R.string.analyte_potassium
            LabAnalyteFfi.CREATININE -> R.string.analyte_creatinine
            LabAnalyteFfi.ALT -> R.string.analyte_alt
            LabAnalyteFfi.AST -> R.string.analyte_ast
        },
    )

private fun deadSpaceLabel(context: Context, preset: SyringeDeadSpacePresetFfi): String =
    context.getString(
        when (preset) {
            SyringeDeadSpacePresetFfi.FIXED_NEEDLE_INSULIN -> R.string.dead_space_fixed_insulin
            SyringeDeadSpacePresetFfi.LOW_DEAD_SPACE_DETACHABLE ->
                R.string.dead_space_low_detachable
            SyringeDeadSpacePresetFfi.STANDARD_LUER_LOCK -> R.string.dead_space_standard_luer
        },
    )

private fun esterLabel(context: Context, ester: HormoneEsterFfi): String =
    context.getString(
        when (ester) {
            HormoneEsterFfi.FREE_ESTRADIOL -> R.string.ester_free_estradiol
            HormoneEsterFfi.ESTRADIOL_BENZOATE -> R.string.ester_estradiol_benzoate
            HormoneEsterFfi.ESTRADIOL_VALERATE -> R.string.ester_estradiol_valerate
            HormoneEsterFfi.ESTRADIOL_ENANTHATE -> R.string.ester_estradiol_enanthate
            HormoneEsterFfi.ESTRADIOL_CYPIONATE -> R.string.ester_estradiol_cypionate
            HormoneEsterFfi.ESTRADIOL_UNDECYLATE -> R.string.ester_estradiol_undecylate
            HormoneEsterFfi.FREE_TESTOSTERONE -> R.string.ester_free_testosterone
            HormoneEsterFfi.TESTOSTERONE_PROPIONATE -> R.string.ester_testosterone_propionate
            HormoneEsterFfi.TESTOSTERONE_ENANTHATE -> R.string.ester_testosterone_enanthate
            HormoneEsterFfi.TESTOSTERONE_CYPIONATE -> R.string.ester_testosterone_cypionate
            HormoneEsterFfi.TESTOSTERONE_UNDECANOATE -> R.string.ester_testosterone_undecanoate
        },
    )

private fun esterSpinnerLabel(context: Context, ester: HormoneEsterFfi?): String =
    if (ester == null) context.getString(R.string.ester_none) else esterLabel(context, ester)

private fun pkPresetLabel(context: Context, preset: EstradiolPresetFfi): String =
    context.getString(
        when (preset) {
            EstradiolPresetFfi.EB_IM -> R.string.pk_preset_eb_im
            EstradiolPresetFfi.EV_IM -> R.string.pk_preset_ev_im
            EstradiolPresetFfi.EC_IM -> R.string.pk_preset_ec_im
            EstradiolPresetFfi.EEN_IM -> R.string.pk_preset_een_im
            EstradiolPresetFfi.EUN_IM -> R.string.pk_preset_eun_im
        },
    )

private fun pkPresetChoiceLabel(context: Context, choice: PkPresetChoice): String = when (choice) {
    is PkPresetChoice.Estradiol -> pkPresetLabel(context, choice.preset)
    is PkPresetChoice.Testosterone ->
        context.getString(
            when (choice.preset) {
                TestosteronePresetFfi.TP_IM -> R.string.pk_preset_tp_im
                TestosteronePresetFfi.TE_IM -> R.string.pk_preset_te_im
                TestosteronePresetFfi.TC_IM -> R.string.pk_preset_tc_im
                TestosteronePresetFfi.TU_IM -> R.string.pk_preset_tu_im
            },
        )
}

private fun evidenceTierLabel(context: Context, rawTier: String): String = when (rawTier) {
    "tier_1_clinical" -> context.getString(R.string.tier_clinical)
    "tier_2_specialist" -> context.getString(R.string.tier_specialist)
    "tier_3_harm_reduction" -> context.getString(R.string.tier_harm_reduction)
    else -> rawTier
}

private fun contentModeLabel(context: Context, rawMode: String): String = when (rawMode) {
    "verbatim_open" -> context.getString(R.string.mode_verbatim_open)
    "cited_summary" -> context.getString(R.string.mode_cited_summary)
    else -> rawMode
}

private fun evidenceQualityLabel(context: Context, quality: PkEvidenceQualityFfi): String =
    context.getString(
        when (quality) {
            PkEvidenceQualityFfi.HIGH -> R.string.evidence_high
            PkEvidenceQualityFfi.MODERATE -> R.string.evidence_moderate
            PkEvidenceQualityFfi.MODERATE_LOW -> R.string.evidence_moderate_low
            PkEvidenceQualityFfi.LOW_HIGH_UNCERTAINTY -> R.string.evidence_low_high_uncertainty
        },
    )
