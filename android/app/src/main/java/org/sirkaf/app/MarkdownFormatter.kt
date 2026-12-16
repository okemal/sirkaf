package org.sirkaf.app

import android.content.Context
import android.graphics.Typeface
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.text.style.LeadingMarginSpan
import android.text.style.RelativeSizeSpan
import android.text.style.StyleSpan
import android.text.style.TypefaceSpan
import android.util.TypedValue

sealed class MarkdownInline {
    data class Plain(val text: String) : MarkdownInline()
    data class Bold(val children: List<MarkdownInline>) : MarkdownInline()
    data class Italic(val children: List<MarkdownInline>) : MarkdownInline()
    data class BoldItalic(val children: List<MarkdownInline>) : MarkdownInline()
    data class Code(val text: String) : MarkdownInline()
    data class Link(val label: String, val url: String) : MarkdownInline()
}

sealed class MarkdownBlock {
    data class Heading(val level: Int, val inlines: List<MarkdownInline>) : MarkdownBlock()
    data class Paragraph(val inlines: List<MarkdownInline>) : MarkdownBlock()
    data class BulletItem(val indentLevel: Int, val inlines: List<MarkdownInline>) : MarkdownBlock()
    data class OrderedItem(val marker: String, val indentLevel: Int, val inlines: List<MarkdownInline>) : MarkdownBlock()
}

private val HEADING_REGEX = Regex("""^(#{1,3})\s+(.+?)\s*#*$""")
private val BULLET_REGEX = Regex("""^(\s*)[-*+]\s+(.+)$""")
private val ORDERED_REGEX = Regex("""^(\s*)(\d+)\.\s+(.+)$""")

/**
 * Pure-JVM lightweight Markdown block parser for Sirkaf KB entries.
 * Supports headings (#/##/###), nested bullet lists, numbered lists,
 * paragraphs, and inline bold/italic/code/links without WebView or
 * third-party Markdown libraries.
 */
fun parseMarkdownBlocks(raw: String, duplicateTitle: String? = null): List<MarkdownBlock> {
    val lines = raw.replace("\r\n", "\n").replace('\r', '\n').split('\n')
    val blocks = mutableListOf<MarkdownBlock>()
    val paragraphLines = mutableListOf<String>()
    val normalizedDupTitle = duplicateTitle?.trim()
    var checkedLeadingHeading = false

    fun flushParagraph() {
        if (paragraphLines.isEmpty()) return
        val joined = paragraphLines.joinToString(" ") { it.trim() }.trim()
        paragraphLines.clear()
        if (joined.isNotEmpty()) {
            blocks += MarkdownBlock.Paragraph(parseMarkdownInlines(joined))
        }
    }

    for (rawLine in lines) {
        val trimmed = rawLine.trim()
        if (trimmed.isEmpty()) {
            flushParagraph()
            continue
        }

        val headingMatch = HEADING_REGEX.matchEntire(trimmed)
        if (headingMatch != null) {
            flushParagraph()
            val level = headingMatch.groupValues[1].length
            val text = headingMatch.groupValues[2].trim()
            if (!checkedLeadingHeading &&
                blocks.isEmpty() &&
                level == 1 &&
                normalizedDupTitle != null &&
                text.equals(normalizedDupTitle, ignoreCase = true)
            ) {
                checkedLeadingHeading = true
                continue
            }
            checkedLeadingHeading = true
            blocks += MarkdownBlock.Heading(level, parseMarkdownInlines(text))
            continue
        }

        val bulletMatch = BULLET_REGEX.matchEntire(rawLine)
        if (bulletMatch != null) {
            flushParagraph()
            checkedLeadingHeading = true
            val indentSpaces = bulletMatch.groupValues[1].replace("\t", "  ").length
            val indentLevel = (indentSpaces / 2).coerceAtMost(3)
            val content = bulletMatch.groupValues[2].trim()
            blocks += MarkdownBlock.BulletItem(indentLevel, parseMarkdownInlines(content))
            continue
        }

        val orderedMatch = ORDERED_REGEX.matchEntire(rawLine)
        if (orderedMatch != null) {
            flushParagraph()
            checkedLeadingHeading = true
            val indentSpaces = orderedMatch.groupValues[1].replace("\t", "  ").length
            val indentLevel = (indentSpaces / 2).coerceAtMost(3)
            val marker = "${orderedMatch.groupValues[2]}."
            val content = orderedMatch.groupValues[3].trim()
            blocks += MarkdownBlock.OrderedItem(marker, indentLevel, parseMarkdownInlines(content))
            continue
        }

        checkedLeadingHeading = true
        paragraphLines += trimmed
    }

    flushParagraph()
    return blocks
}

fun parseMarkdownInlines(text: String): List<MarkdownInline> {
    val result = mutableListOf<MarkdownInline>()
    val plain = StringBuilder()
    var i = 0

    fun flushPlain() {
        if (plain.isNotEmpty()) {
            result += MarkdownInline.Plain(plain.toString())
            plain.setLength(0)
        }
    }

    while (i < text.length) {
        // Escaped punctuation (e.g., \* or \_)
        if (text[i] == '\\' && i + 1 < text.length && text[i + 1] in "*_`[]()\\") {
            plain.append(text[i + 1])
            i += 2
            continue
        }

        // Inline code: `code`
        if (text[i] == '`') {
            val end = text.indexOf('`', startIndex = i + 1)
            if (end > i + 1) {
                flushPlain()
                result += MarkdownInline.Code(text.substring(i + 1, end))
                i = end + 1
                continue
            }
        }

        // Markdown link: [label](url)
        if (text[i] == '[') {
            val closeBracket = text.indexOf(']', startIndex = i + 1)
            if (closeBracket > i + 1 && closeBracket + 1 < text.length && text[closeBracket + 1] == '(') {
                val closeParen = text.indexOf(')', startIndex = closeBracket + 2)
                if (closeParen > closeBracket + 2) {
                    val label = text.substring(i + 1, closeBracket)
                    val url = text.substring(closeBracket + 2, closeParen)
                    flushPlain()
                    result += MarkdownInline.Link(label, url)
                    i = closeParen + 1
                    continue
                }
            }
        }

        // Bold + Italic: ***text***
        if (text.startsWith("***", startIndex = i)) {
            val end = findClosingDelimiter(text, "***", startIndex = i + 3)
            if (end > i + 3) {
                flushPlain()
                result += MarkdownInline.BoldItalic(parseMarkdownInlines(text.substring(i + 3, end)))
                i = end + 3
                continue
            }
        }

        // Bold: **text**
        if (text.startsWith("**", startIndex = i)) {
            val end = findClosingDelimiter(text, "**", startIndex = i + 2)
            if (end > i + 2) {
                flushPlain()
                result += MarkdownInline.Bold(parseMarkdownInlines(text.substring(i + 2, end)))
                i = end + 2
                continue
            }
        }

        // Italic: *text* (never match loose spaced multiplication like "2 * 3")
        if (text[i] == '*' && i + 1 < text.length && !text[i + 1].isWhitespace()) {
            val end = findClosingSingleAsterisk(text, startIndex = i + 1)
            if (end > i + 1) {
                flushPlain()
                result += MarkdownInline.Italic(parseMarkdownInlines(text.substring(i + 1, end)))
                i = end + 1
                continue
            }
        }

        plain.append(text[i])
        i += 1
    }

    flushPlain()
    return result
}

private fun findClosingDelimiter(text: String, delimiter: String, startIndex: Int): Int {
    var idx = startIndex
    while (idx < text.length) {
        val found = text.indexOf(delimiter, startIndex = idx)
        if (found < 0) return -1
        if (found > startIndex && !text[found - 1].isWhitespace()) {
            return found
        }
        idx = found + delimiter.length
    }
    return -1
}

private fun findClosingSingleAsterisk(text: String, startIndex: Int): Int {
    var idx = startIndex
    while (idx < text.length) {
        if (text[idx] == '*') {
            // Skip double-asterisk tokens inside italic spans.
            if (idx + 1 < text.length && text[idx + 1] == '*') {
                idx += 2
                continue
            }
            if (idx > startIndex && !text[idx - 1].isWhitespace()) {
                return idx
            }
        }
        idx += 1
    }
    return -1
}

fun renderMarkdown(
    context: Context,
    raw: String,
    duplicateTitle: String? = null,
): CharSequence {
    val blocks = parseMarkdownBlocks(raw, duplicateTitle)
    if (blocks.isEmpty()) return raw.trim()

    val builder = SpannableStringBuilder()
    val accentColor = context.getColor(R.color.sirkaf_accent)
    val mutedColor = context.getColor(R.color.sirkaf_on_surface_muted)
    val indentStepPx = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        14f,
        context.resources.displayMetrics,
    ).toInt()
    val hangingPx = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        16f,
        context.resources.displayMetrics,
    ).toInt()

    blocks.forEachIndexed { index, block ->
        if (index > 0) {
            val prev = blocks[index - 1]
            val tightList = isListItem(prev) && isListItem(block)
            builder.append(if (tightList) "\n" else "\n\n")
        }
        val blockStart = builder.length
        when (block) {
            is MarkdownBlock.Heading -> {
                appendInlines(builder, block.inlines, accentColor)
                val blockEnd = builder.length
                val scale = when (block.level) {
                    1 -> 1.15f
                    2 -> 1.08f
                    else -> 1.03f
                }
                builder.setSpan(StyleSpan(Typeface.BOLD), blockStart, blockEnd, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                builder.setSpan(RelativeSizeSpan(scale), blockStart, blockEnd, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            is MarkdownBlock.Paragraph -> {
                val isStandaloneItalicNote =
                    block.inlines.size == 1 && block.inlines.first() is MarkdownInline.Italic
                appendInlines(builder, block.inlines, accentColor)
                val blockEnd = builder.length
                if (isStandaloneItalicNote) {
                    builder.setSpan(
                        ForegroundColorSpan(mutedColor),
                        blockStart,
                        blockEnd,
                        Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                    )
                    builder.setSpan(
                        RelativeSizeSpan(0.92f),
                        blockStart,
                        blockEnd,
                        Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                    )
                }
            }
            is MarkdownBlock.BulletItem -> {
                val bulletGlyph = if (block.indentLevel == 0) "• " else "◦ "
                builder.append(bulletGlyph)
                builder.setSpan(
                    ForegroundColorSpan(accentColor),
                    blockStart,
                    blockStart + bulletGlyph.length,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
                appendInlines(builder, block.inlines, accentColor)
                val blockEnd = builder.length
                val firstMargin = block.indentLevel * indentStepPx
                builder.setSpan(
                    LeadingMarginSpan.Standard(firstMargin, firstMargin + hangingPx),
                    blockStart,
                    blockEnd,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
            }
            is MarkdownBlock.OrderedItem -> {
                val prefix = "${block.marker} "
                builder.append(prefix)
                builder.setSpan(
                    StyleSpan(Typeface.BOLD),
                    blockStart,
                    blockStart + prefix.length,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
                builder.setSpan(
                    ForegroundColorSpan(accentColor),
                    blockStart,
                    blockStart + prefix.length,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
                appendInlines(builder, block.inlines, accentColor)
                val blockEnd = builder.length
                val firstMargin = block.indentLevel * indentStepPx
                builder.setSpan(
                    LeadingMarginSpan.Standard(firstMargin, firstMargin + hangingPx + indentStepPx / 2),
                    blockStart,
                    blockEnd,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
            }
        }
    }

    return builder
}

private fun isListItem(block: MarkdownBlock): Boolean =
    block is MarkdownBlock.BulletItem || block is MarkdownBlock.OrderedItem

private fun appendInlines(
    builder: SpannableStringBuilder,
    inlines: List<MarkdownInline>,
    accentColor: Int,
) {
    for (inline in inlines) {
        val start = builder.length
        when (inline) {
            is MarkdownInline.Plain -> builder.append(inline.text)
            is MarkdownInline.Bold -> {
                appendInlines(builder, inline.children, accentColor)
                builder.setSpan(StyleSpan(Typeface.BOLD), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            is MarkdownInline.Italic -> {
                appendInlines(builder, inline.children, accentColor)
                builder.setSpan(StyleSpan(Typeface.ITALIC), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            is MarkdownInline.BoldItalic -> {
                appendInlines(builder, inline.children, accentColor)
                builder.setSpan(StyleSpan(Typeface.BOLD_ITALIC), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            is MarkdownInline.Code -> {
                builder.append(inline.text)
                builder.setSpan(TypefaceSpan("monospace"), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                builder.setSpan(RelativeSizeSpan(0.92f), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            is MarkdownInline.Link -> {
                builder.append(inline.label)
                builder.setSpan(ForegroundColorSpan(accentColor), start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
        }
    }
}
