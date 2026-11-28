@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package ai.ara.app

/*
 * Moved here 2026-11-27 from the tail of SkillsScreen.kt — it belongs with
 * its own name, both for readability and so searching for "SettingsScreen"
 * actually lands on the file that defines it. No behaviour change: this is
 * the exact same composable, now compiled from its own file.
 */

import android.text.format.Formatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONObject

@Composable
fun SettingsScreen(
    bridge: CoreBridge,
    reduceMotion: Boolean,
    onReduceMotionChange: (Boolean) -> Unit,
    speakReplies: Boolean,
    onSpeakRepliesChange: (Boolean) -> Unit,
    enterSends: Boolean = false,
    onEnterSendsChange: (Boolean) -> Unit = {},
    themeMode: ThemeMode = ThemeMode.System,
    onThemeModeChange: (ThemeMode) -> Unit = {},
    languageLabel: String = "",
    onLanguageToggle: () -> Unit = {},
) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var storage by remember { mutableStateOf<JSONObject?>(null) }
    var strictOffline by remember { mutableStateOf(false) }
    var reload by remember { mutableIntStateOf(0) }
    LaunchedEffect(reload) {
        storage = bridge.io { JSONObject(storageInfo()) }
        strictOffline = bridge.io { strictOffline() }
    }
    val gib = 1L shl 30

    LazyColumn(Modifier.fillMaxWidth().padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            Text(
                stringResource(R.string.tab_settings),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        item {
            // UI language (controls spec 2: moved here from the top bar).
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().clickable(onClick = onLanguageToggle).padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.language_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.language_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Text(languageLabel, color = MaterialTheme.colorScheme.primary)
                }
            }
        }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.theme_title), style = MaterialTheme.typography.titleMedium)
                    // FlowRow everywhere chips can outnumber the width: a plain
                    // Row CLIPS on narrow phones (the 4-chip storage row and the
                    // 5-chip voice-language row did - user report 2026-11-28).
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            ThemeMode.System to R.string.theme_system,
                            ThemeMode.Light to R.string.theme_light,
                            ThemeMode.Dark to R.string.theme_dark,
                        ).forEach { (mode, label) ->
                            FilterChip(
                                selected = themeMode == mode,
                                onClick = { onThemeModeChange(mode) },
                                label = { Text(stringResource(label)) },
                            )
                        }
                    }
                }
            }
        }
        storage?.let { st ->
            item {
                Card(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(stringResource(R.string.storage_limit), style = MaterialTheme.typography.titleMedium)
                        Text(
                            stringResource(
                                R.string.storage_used,
                                Formatter.formatShortFileSize(ctx, st.getLong("models_bytes")),
                            ),
                        )
                        val cap = if (st.isNull("cap_bytes")) 0L else st.getLong("cap_bytes")
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            listOf(0L, 2 * gib, 4 * gib, 8 * gib).forEach { v ->
                                FilterChip(
                                    selected = cap == v,
                                    onClick = { scope.launch { bridge.io { setStorageCap(v.toULong()) }; reload++ } },
                                    label = {
                                        Text(if (v == 0L) stringResource(R.string.no_limit) else "${v / gib} GB")
                                    },
                                )
                            }
                        }
                        Text(stringResource(R.string.context_size), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.context_note), style = MaterialTheme.typography.bodySmall)
                        val ctxTokens = st.getInt("context_tokens")
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            listOf(2048, 4096, 8192).forEach { v ->
                                FilterChip(
                                    selected = ctxTokens == v,
                                    onClick = { scope.launch { bridge.io { setContextTokens(v.toUInt()) }; reload++ } },
                                    label = { Text("${v / 1024}K") },
                                )
                            }
                        }
                    }
                }
            }
        }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(stringResource(R.string.privacy_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.privacy_body))
                    Text(
                        stringResource(R.string.core_version, bridge.core.let { uniffi.ara_ffi.coreVersion() }),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
        item {
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.strict_offline_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.strict_offline_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Switch(strictOffline, { on ->
                        strictOffline = on
                        scope.launch { bridge.io { setStrictOffline(on) } }
                    })
                }
            }
        }
        item { ConnectedAccountsSection(bridge, strictOffline) }
        item { ApiHubSection(bridge, strictOffline) }
        item { SmartHomeSection(bridge) }
        item {
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.reduce_motion_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.reduce_motion_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Switch(reduceMotion, onReduceMotionChange)
                }
            }
        }
        item {
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.speak_replies_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.speak_replies_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Switch(speakReplies, onSpeakRepliesChange)
                }
            }
        }
        item {
            // "Enter sends" (controls spec 1, default off).
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.enter_sends_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.enter_sends_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Switch(enterSends, onEnterSendsChange)
                }
            }
        }
        item {
            // Voice language for speech recognition (whisper decode + Android
            // fallback) and spoken replies; "auto" follows the UI language.
            val ctx = LocalContext.current
            var voiceLang by remember { mutableStateOf(voiceLanguagePref(ctx)) }
            Card(Modifier.fillMaxWidth()) {
                Column(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text(stringResource(R.string.voice_language_title), style = MaterialTheme.typography.titleMedium)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        val options = listOf(
                            "auto" to stringResource(R.string.voice_lang_auto),
                            "ar" to "العربية",
                            "en" to "English",
                            "tr" to "Türkçe",
                            "es" to "Español",
                        )
                        options.forEach { (code, label) ->
                            FilterChip(
                                selected = voiceLang == code,
                                onClick = { voiceLang = code; writeVoiceLanguagePref(ctx, code) },
                                label = { Text(label) },
                            )
                        }
                    }
                }
            }
        }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(
                    Modifier.fillMaxWidth().padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(stringResource(R.string.about_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.about_ceos), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.about_ceo_ibrahim), style = MaterialTheme.typography.bodyMedium)
                    Text(stringResource(R.string.about_ceo_alaa), style = MaterialTheme.typography.bodyMedium)
                }
            }
        }
        item {
            var showTerms by remember { mutableStateOf(false) }
            androidx.compose.material3.TextButton(onClick = { showTerms = true }) {
                Text(stringResource(R.string.terms_link), style = MaterialTheme.typography.bodySmall)
            }
            if (showTerms) TermsDialog { showTerms = false }
        }
        item { Text("", Modifier.padding(bottom = 24.dp)) }
    }
}
