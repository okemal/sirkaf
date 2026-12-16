package org.sirkaf.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.util.AttributeSet
import android.util.TypedValue
import android.view.View
import java.util.Locale
import uniffi.sirkaf.PkPointFfi

/**
 * Lightweight in-memory canvas plot for the educational 3-compartment PK curve.
 * Draws the population variability band and median concentration line with
 * zero third-party charting dependencies. The full numeric table is rendered
 * in the adjacent TextView for TalkBack users.
 */
class PkCurveView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
) : View(context, attrs) {

    private var points: List<PkPointFfi> = emptyList()
    private var legendMedianLabel: String = "Median"
    private var legendBandLabel: String = "Band"
    private var yUnitLabel: String = "pg/mL"
    private val bandPath = Path()
    private val medianPath = Path()

    private val bandPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = context.getColor(R.color.sirkaf_accent)
        alpha = 64
    }

    private val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = context.getColor(R.color.sirkaf_accent)
        strokeWidth = dp(2.5f)
        strokeJoin = Paint.Join.ROUND
        strokeCap = Paint.Cap.ROUND
    }

    private val gridPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = context.getColor(R.color.sirkaf_border)
        strokeWidth = dp(1f)
    }

    private val axisPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = context.getColor(R.color.sirkaf_on_surface_muted)
        strokeWidth = dp(1f)
    }

    private val labelPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = context.getColor(R.color.sirkaf_on_surface_muted)
        textSize = sp(10f)
    }

    fun setLegendLabels(medianLabel: String, bandLabel: String, unitLabel: String = "pg/mL") {
        legendMedianLabel = medianLabel
        legendBandLabel = bandLabel
        yUnitLabel = unitLabel
        invalidate()
    }

    fun setCurve(newPoints: List<PkPointFfi>) {
        points = newPoints.filter {
            it.timeDays.isFinite() &&
                it.medianConcentration.isFinite() &&
                it.lowBandConcentration.isFinite() &&
                it.highBandConcentration.isFinite()
        }
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (points.size < 2) return

        val widthPx = width.toFloat()
        val heightPx = height.toFloat()
        if (widthPx <= 0f || heightPx <= 0f) return

        val left = dp(52f)
        val right = widthPx - dp(10f)
        val top = dp(24f)
        val bottom = heightPx - dp(28f)
        if (right <= left || bottom <= top) return

        // Top compact legend strip (unit on left, median line + band swatches on right).
        val legendBaseline = dp(13f)
        canvas.drawText(yUnitLabel, dp(4f), legendBaseline, labelPaint)
        val bandTextW = labelPaint.measureText(legendBandLabel)
        val medianTextW = labelPaint.measureText(legendMedianLabel)
        val swatchW = dp(12f)
        val gap = dp(4f)
        val bandTextX = right - bandTextW
        val bandSwatchRight = bandTextX - gap
        val bandSwatchLeft = bandSwatchRight - swatchW
        canvas.drawRect(
            bandSwatchLeft,
            legendBaseline - dp(8f),
            bandSwatchRight,
            legendBaseline,
            bandPaint,
        )
        canvas.drawText(legendBandLabel, bandTextX, legendBaseline, labelPaint)

        val medianTextX = bandSwatchLeft - dp(10f) - medianTextW
        val medianLineRight = medianTextX - gap
        val medianLineLeft = medianLineRight - swatchW
        val lineY = legendBaseline - dp(4f)
        canvas.drawLine(medianLineLeft, lineY, medianLineRight, lineY, linePaint)
        canvas.drawText(legendMedianLabel, medianTextX, legendBaseline, labelPaint)

        val minTime = points.first().timeDays
        val maxTime = points.last().timeDays
        val timeSpan = (maxTime - minTime).takeIf { it > 0.0 } ?: 1.0
        val maxConc = points.maxOf { it.highBandConcentration }.takeIf { it > 0.0 } ?: 1.0

        fun x(time: Double): Float =
            (left + ((time - minTime) / timeSpan) * (right - left)).toFloat()

        fun y(conc: Double): Float =
            (bottom - (conc.coerceAtLeast(0.0) / maxConc) * (bottom - top)).toFloat()

        // Horizontal grid lines and y-axis labels (0, mid, max).
        for (step in 0..2) {
            val value = maxConc * step / 2.0
            val gy = y(value)
            canvas.drawLine(left, gy, right, gy, gridPaint)
            val label = formatAxis(value)
            val metrics = labelPaint.fontMetrics
            val baseline = gy - (metrics.ascent + metrics.descent) / 2f
            canvas.drawText(label, dp(4f), baseline.coerceIn(top + 10f, bottom + 8f), labelPaint)
        }

        // Axes.
        canvas.drawLine(left, top, left, bottom, axisPaint)
        canvas.drawLine(left, bottom, right, bottom, axisPaint)

        // Variability band polygon: high band left-to-right, low band back.
        bandPath.reset()
        points.forEachIndexed { index, point ->
            val px = x(point.timeDays)
            val py = y(point.highBandConcentration)
            if (index == 0) bandPath.moveTo(px, py) else bandPath.lineTo(px, py)
        }
        for (index in points.indices.reversed()) {
            val point = points[index]
            bandPath.lineTo(x(point.timeDays), y(point.lowBandConcentration))
        }
        bandPath.close()
        canvas.drawPath(bandPath, bandPaint)

        // Median concentration line.
        medianPath.reset()
        points.forEachIndexed { index, point ->
            val px = x(point.timeDays)
            val py = y(point.medianConcentration)
            if (index == 0) medianPath.moveTo(px, py) else medianPath.lineTo(px, py)
        }
        canvas.drawPath(medianPath, linePaint)

        // X-axis time labels.
        val startLabel = "${formatAxis(minTime)} d"
        val endLabel = "${formatAxis(maxTime)} d"
        canvas.drawText(startLabel, left - dp(4f), heightPx - dp(8f), labelPaint)
        val endWidth = labelPaint.measureText(endLabel)
        canvas.drawText(endLabel, right - endWidth, heightPx - dp(8f), labelPaint)
    }

    // Zero-PHI privacy invariant: never serialize evaluated PK curve points into
    // Android onSaveInstanceState Bundles; calculator state remains volatile in memory.

    private fun formatAxis(value: Double): String = when {
        value >= 100.0 -> String.format(Locale.US, "%.0f", value)
        value >= 10.0 -> String.format(Locale.US, "%.1f", value)
        else -> String.format(Locale.US, "%.2f", value)
    }

    private fun dp(value: Float): Float = value * resources.displayMetrics.density

    private fun sp(value: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, value, resources.displayMetrics)
}
