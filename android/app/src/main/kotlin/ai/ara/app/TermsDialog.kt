package ai.ara.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

/**
 * الشروط والأحكام — opened from a small text link at the bottom of
 * Settings, like any app (user request 2026-11-28). Full-screen dialog so
 * the terms are a page, not a squashed popup; the text lives in
 * strings.xml (Arabic + English) so the translator workflow covers it.
 * Sections flagged in the report as owner decisions are written there in
 * the same words used here.
 */
@Composable
fun TermsDialog(onDismiss: () -> Unit) {
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Card(Modifier.fillMaxSize().padding(12.dp)) {
            Column(Modifier.fillMaxSize().padding(16.dp)) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        stringResource(R.string.terms_title),
                        style = MaterialTheme.typography.headlineSmall,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = onDismiss) { Text(stringResource(R.string.close)) }
                }
                LazyColumn(
                    Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    items(TERMS_SECTIONS.size) { i ->
                        val (title, body) = TERMS_SECTIONS[i]
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(stringResource(title), style = MaterialTheme.typography.titleMedium)
                            Text(stringResource(body), style = MaterialTheme.typography.bodyMedium)
                        }
                    }
                    item { Text("", Modifier.padding(bottom = 16.dp)) }
                }
            }
        }
    }
}

private val TERMS_SECTIONS = listOf(
    R.string.terms_s1_title to R.string.terms_s1_body,
    R.string.terms_s2_title to R.string.terms_s2_body,
    R.string.terms_s3_title to R.string.terms_s3_body,
    R.string.terms_s4_title to R.string.terms_s4_body,
    R.string.terms_s5_title to R.string.terms_s5_body,
    R.string.terms_s6_title to R.string.terms_s6_body,
    R.string.terms_s7_title to R.string.terms_s7_body,
    R.string.terms_s8_title to R.string.terms_s8_body,
    R.string.terms_s9_title to R.string.terms_s9_body,
)
