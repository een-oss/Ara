package ai.ara.app

import androidx.compose.ui.res.stringResource
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.clickable
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp

/**
 * Minimal Markdown subset for chat bubbles (code-review item 9):
 * **bold**, `inline code`, fenced code blocks and "- " bullets. Anything
 * else renders as plain text - never as raw stray markers and never
 * interpreted as HTML. The parser is pure so JVM tests cover it.
 */
sealed interface MdBlock {
    data class Paragraph(val spans: List<MdSpan>) : MdBlock
    data class Code(val text: String) : MdBlock
    /** # .. #### headings; level 1 renders largest. */
    data class Heading(val level: Int, val spans: List<MdSpan>) : MdBlock
}

data class MdSpan(val text: String, val bold: Boolean = false, val code: Boolean = false)

fun parseMarkdown(text: String): List<MdBlock> {
    val blocks = ArrayList<MdBlock>()
    val lines = text.split('\n')
    var i = 0
    val para = StringBuilder()

    fun flushPara() {
        if (para.isNotBlank()) {
            blocks += MdBlock.Paragraph(parseInline(para.toString().trim()))
            para.clear()
        } else {
            para.clear()
        }
    }

    while (i < lines.size) {
        val line = lines[i]
        when {
            line.trimStart().startsWith("```") -> {
                flushPara()
                val code = StringBuilder()
                i++
                while (i < lines.size && !lines[i].trimStart().startsWith("```")) {
                    if (code.isNotEmpty()) code.append('\n')
                    code.append(lines[i])
                    i++
                }
                i++ // skip the closing fence (or run off the end)
                blocks += MdBlock.Code(code.toString().trimEnd())
            }
            line.isBlank() -> {
                flushPara()
                i++
            }
            // ATX headings (# to ####). A heading is its own block so it
            // never merges into the paragraph above it.
            line.trimStart().startsWith("#") -> {
                val t = line.trimStart()
                val level = t.takeWhile { it == '#' }.length
                val headingText = t.drop(level).trim()
                if (level in 1..4 && headingText.isNotEmpty() && t.getOrNull(level) == ' ') {
                    flushPara()
                    blocks += MdBlock.Heading(level, parseInline(headingText))
                    i++
                } else {
                    if (para.isNotEmpty()) para.append('\n')
                    para.append(t)
                    i++
                }
            }
            else -> {
                val t = line.trim()
                val bullet = t.startsWith("- ") || t.startsWith("* ")
                if (para.isNotEmpty()) para.append('\n')
                if (bullet) para.append("• ").append(t.drop(2)) else para.append(t)
                i++
            }
        }
    }
    flushPara()
    return blocks
}

/** Inline parsing: **bold** and `code`. First marker wins; an unmatched
 *  marker stays as literal text. */
fun parseInline(text: String): List<MdSpan> {
    val spans = ArrayList<MdSpan>()
    var rest = text
    while (rest.isNotEmpty()) {
        val boldAt = rest.indexOf("**")
        val codeAt = rest.indexOf('`')
        when {
            boldAt >= 0 && (codeAt < 0 || boldAt < codeAt) -> {
                val end = rest.indexOf("**", boldAt + 2)
                if (end < 0) {
                    spans += MdSpan(rest)
                    break
                }
                if (boldAt > 0) spans += MdSpan(rest.substring(0, boldAt))
                spans += MdSpan(rest.substring(boldAt + 2, end), bold = true)
                rest = rest.substring(end + 2)
            }
            codeAt >= 0 -> {
                val end = rest.indexOf('`', codeAt + 1)
                if (end < 0) {
                    spans += MdSpan(rest)
                    break
                }
                if (codeAt > 0) spans += MdSpan(rest.substring(0, codeAt))
                spans += MdSpan(rest.substring(codeAt + 1, end), code = true)
                rest = rest.substring(end + 1)
            }
            else -> {
                spans += MdSpan(rest)
                break
            }
        }
    }
    return spans
}

@Composable
fun MarkdownText(text: String, modifier: Modifier = Modifier) {
    Column(modifier) {
        parseMarkdown(text).forEach { block ->
            when (block) {
                is MdBlock.Code -> {
                    // C13: monospace, neutral container, horizontal scroll
                    // for long lines, and a copy button per block.
                    val ctx = androidx.compose.ui.platform.LocalContext.current
                    // Code is ALWAYS LTR: inside an RTL bubble, an RTL
                    // layout direction scrambles punctuation and indentation.
                    androidx.compose.runtime.CompositionLocalProvider(
                        androidx.compose.ui.platform.LocalLayoutDirection provides
                            androidx.compose.ui.unit.LayoutDirection.Ltr,
                    ) {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .padding(vertical = 4.dp)
                            .background(MaterialTheme.colorScheme.surfaceContainer, RoundedCornerShape(8.dp))
                            .padding(8.dp),
                    ) {
                        Row(
                            Modifier.horizontalScroll(androidx.compose.foundation.rememberScrollState()),
                        ) {
                            Text(
                                block.text,
                                fontFamily = FontFamily.Monospace,
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }
                        Text(
                            stringResource(R.string.copy),
                            color = MaterialTheme.colorScheme.primary,
                            style = MaterialTheme.typography.labelSmall,
                            modifier = Modifier
                                .align(androidx.compose.ui.Alignment.End)
                                .clickable {
                                    ctx.getSystemService(android.content.ClipboardManager::class.java)
                                        ?.setPrimaryClip(
                                            android.content.ClipData.newPlainText("Ara", block.text))
                                }
                                .padding(4.dp),
                        )
                    }
                    }
                }
                is MdBlock.Heading -> {
                    val annotated = buildAnnotatedString {
                        block.spans.forEach { sp ->
                            if (sp.bold) withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(sp.text) }
                            else append(sp.text)
                        }
                    }
                    Text(
                        annotated,
                        style = when (block.level) {
                            1 -> MaterialTheme.typography.titleLarge
                            2 -> MaterialTheme.typography.titleMedium
                            else -> MaterialTheme.typography.titleSmall
                        },
                        fontWeight = FontWeight.Bold,
                        modifier = Modifier.padding(vertical = 2.dp),
                    )
                }
                is MdBlock.Paragraph -> {
                    val codeBg = MaterialTheme.colorScheme.surface
                    val annotated = buildAnnotatedString {
                        block.spans.forEach { s ->
                            when {
                                s.code -> withStyle(
                                    SpanStyle(fontFamily = FontFamily.Monospace, background = codeBg),
                                ) { append(s.text) }
                                s.bold -> withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(s.text) }
                                else -> append(s.text)
                            }
                        }
                    }
                    Text(annotated, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }
    }
}
