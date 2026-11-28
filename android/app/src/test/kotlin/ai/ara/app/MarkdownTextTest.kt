package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pure-logic coverage for the chat Markdown subset (code-review item 9). */
class MarkdownTextTest {

    @Test
    fun boldParses() {
        val spans = parseInline("this is **important** text")
        assertEquals(3, spans.size)
        assertEquals("important", spans[1].text)
        assertTrue(spans[1].bold)
    }

    @Test
    fun inlineCodeParses() {
        val spans = parseInline("run `cargo test` now")
        assertEquals("cargo test", spans[1].text)
        assertTrue(spans[1].code)
    }

    @Test
    fun unmatchedMarkersStayLiteral() {
        val spans = parseInline("a ** b ` c")
        assertEquals(1, spans.size)
        assertEquals("a ** b ` c", spans[0].text)
    }

    @Test
    fun fencedCodeBlockParses() {
        val blocks = parseMarkdown("before\n```\nval x = 1\nval y = 2\n```\nafter")
        assertEquals(3, blocks.size)
        assertTrue(blocks[1] is MdBlock.Code)
        assertEquals("val x = 1\nval y = 2", (blocks[1] as MdBlock.Code).text)
    }

    @Test
    fun unclosedFenceStillParses() {
        val blocks = parseMarkdown("```\ncode without end")
        assertEquals(1, blocks.size)
        assertEquals("code without end", (blocks[0] as MdBlock.Code).text)
    }

    @Test
    fun bulletsBecomeDotPrefix() {
        val blocks = parseMarkdown("- one\n- two")
        assertEquals(1, blocks.size)
        val spans = (blocks[0] as MdBlock.Paragraph).spans
        assertEquals("• one\n• two", spans.joinToString("") { it.text })
    }

    @Test
    fun plainTextPassesThrough() {
        val blocks = parseMarkdown("hello world")
        assertEquals(1, blocks.size)
        assertEquals("hello world", (blocks[0] as MdBlock.Paragraph).spans[0].text)
    }
}
