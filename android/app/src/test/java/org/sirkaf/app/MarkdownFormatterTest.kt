package org.sirkaf.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MarkdownFormatterTest {

    @Test
    fun parseMarkdownBlocks_suppressesDuplicateLeadingTitleOnly() {
        val md = """
            # Legal Gender Recognition in Türkiye

            First paragraph.

            ## Authorization Stage

            Second paragraph.
        """.trimIndent()

        val blocks = parseMarkdownBlocks(md, duplicateTitle = "Legal Gender Recognition in Türkiye")
        assertEquals(3, blocks.size)
        assertTrue(blocks[0] is MarkdownBlock.Paragraph)
        val h2 = blocks[1] as MarkdownBlock.Heading
        assertEquals(2, h2.level)
        assertEquals(listOf(MarkdownInline.Plain("Authorization Stage")), h2.inlines)
        assertTrue(blocks[2] is MarkdownBlock.Paragraph)
    }

    @Test
    fun parseMarkdownBlocks_parsesNestedBulletsAndOrderedLists() {
        val md = """
            - **Core Sex Hormones:** Serum Estradiol
            - **Safety Markers:**
              - **Potassium (K+):** Spironolactone check
              - **Hematocrit (%):** Testosterone check
            1. **First Stage:** Petition
            2. **Second Stage:** Registry update
        """.trimIndent()

        val blocks = parseMarkdownBlocks(md)
        assertEquals(6, blocks.size)

        val topBullet = blocks[0] as MarkdownBlock.BulletItem
        assertEquals(0, topBullet.indentLevel)
        assertEquals(
            listOf(
                MarkdownInline.Bold(listOf(MarkdownInline.Plain("Core Sex Hormones:"))),
                MarkdownInline.Plain(" Serum Estradiol"),
            ),
            topBullet.inlines,
        )

        val nestedBullet = blocks[2] as MarkdownBlock.BulletItem
        assertEquals(1, nestedBullet.indentLevel)
        assertEquals(
            listOf(
                MarkdownInline.Bold(listOf(MarkdownInline.Plain("Potassium (K+):"))),
                MarkdownInline.Plain(" Spironolactone check"),
            ),
            nestedBullet.inlines,
        )

        val ordered = blocks[4] as MarkdownBlock.OrderedItem
        assertEquals("1.", ordered.marker)
        assertEquals(0, ordered.indentLevel)
    }

    @Test
    fun parseMarkdownInlines_handlesBoldItalicCodeLinksAndMultilingualText() {
        val inlines = parseMarkdownInlines(
            """**Anayasa Mahkemesi:** *"üreme yeteneğinden"* — `tier_1_clinical` [Mevzuat](https://example.invalid) 2 * 3""",
        )
        assertEquals(
            listOf(
                MarkdownInline.Bold(listOf(MarkdownInline.Plain("Anayasa Mahkemesi:"))),
                MarkdownInline.Plain(" "),
                MarkdownInline.Italic(listOf(MarkdownInline.Plain("\"üreme yeteneğinden\""))),
                MarkdownInline.Plain(" — "),
                MarkdownInline.Code("tier_1_clinical"),
                MarkdownInline.Plain(" "),
                MarkdownInline.Link("Mevzuat", "https://example.invalid"),
                MarkdownInline.Plain(" 2 * 3"),
            ),
            inlines,
        )
    }

    @Test
    fun parseMarkdownInlines_preservesUnderscoresAndArabicText() {
        val text = "**قرار المحكمة:** tier_1_clinical و *تنبيه قانوني*"
        val inlines = parseMarkdownInlines(text)
        assertEquals(
            listOf(
                MarkdownInline.Bold(listOf(MarkdownInline.Plain("قرار المحكمة:"))),
                MarkdownInline.Plain(" tier_1_clinical و "),
                MarkdownInline.Italic(listOf(MarkdownInline.Plain("تنبيه قانوني"))),
            ),
            inlines,
        )
    }
}
