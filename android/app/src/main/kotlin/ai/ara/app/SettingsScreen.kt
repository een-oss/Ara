@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package ai.ara.app

/*
 * Moved here 2026-11-27 from the tail of SkillsScreen.kt — it belongs with
 * its own name, both for readability and so searching for "SettingsScreen"
 * actually lands on the file that defines it.
 *
 * Code-review item 17 (2026-11-28): grouped into labelled sections
 * (Privacy & Network first, then General, Models & Storage, Voice,
 * About); every switch row is a single toggleable surface (the whole row,
 * not just the thumb, and TalkBack announces one switch, not a text plus
 * a switch); the strict-offline switch stays disabled until the real
 * value loads and rolls back if the core rejects the change; the UI
 * language is a proper dialog instead of a cycling button; a storage cap
 * below current usage warns instead of silently blocking downloads; the
 * About section shows the app version, cached core version, and the
 * open-source licenses; Missions gets shortcuts to the system battery
 * and notification settings.
 */

import android.app.Activity
import android.content.Intent
import android.provider.Settings
import android.text.format.Formatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import java.util.Locale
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
) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var storage by remember { mutableStateOf<JSONObject?>(null) }
    var strictOffline by remember { mutableStateOf(false) }
    // Item 17: the strict-offline switch stays disabled until the real
    // value has loaded, so a fast tap can never write a guessed state.
    var strictLoaded by remember { mutableStateOf(false) }
    var reload by remember { mutableIntStateOf(0) }
    LaunchedEffect(reload) {
        storage = bridge.io { JSONObject(storageInfo()) }
        strictOffline = bridge.io { strictOffline() }
        strictLoaded = true
    }
    // Item 17: coreVersion() is a blocking native call; run it once off
    // the main thread, not on every recomposition.
    val coreVersion by produceState(initialValue = "") {
        value = runCatching { bridge.io { uniffi.ara_ffi.coreVersion() } }.getOrDefault("")
    }
    val gib = 1L shl 30
    var languageDialog by remember { mutableStateOf(false) }
    var showLicenses by remember { mutableStateOf(false) }
    var showTerms by remember { mutableStateOf(false) }

    LazyColumn(Modifier.fillMaxWidth().padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            Text(
                stringResource(R.string.tab_settings),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(top = 16.dp),
            )
        }

        // ---- Privacy & Network (first, per item 17) ----
        item { SectionHeader(R.string.section_privacy_network) }
        item {
            SwitchRow(
                title = stringResource(R.string.strict_offline_title),
                note = stringResource(R.string.strict_offline_note),
                checked = strictOffline,
                enabled = strictLoaded,
            ) { on ->
                strictOffline = on
                scope.launch {
                    // Roll back on failure instead of leaving the switch
                    // claiming a state the core never accepted (item 17).
                    runCatching { bridge.io { setStrictOffline(on) } }
                        .onFailure { strictOffline = bridge.io { strictOffline() } }
                }
            }
        }
        item { ConnectedAccountsSection(bridge, strictOffline) }
        item { ApiHubSection(bridge, strictOffline) }
        item { SmartHomeSection(bridge) }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(stringResource(R.string.privacy_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.privacy_body))
                }
            }
        }

        // ---- General ----
        item { SectionHeader(R.string.section_general) }
        item {
            // UI language: a dialog, not a cycling button (item 17).
            Card(Modifier.fillMaxWidth()) {
                Row(
                    Modifier.fillMaxWidth().toggleable(
                        value = languageDialog,
                        role = Role.Button,
                        onValueChange = { languageDialog = it },
                    ).padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.language_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.language_note), style = MaterialTheme.typography.bodySmall)
                    }
                    Text(languageDisplayName(), color = MaterialTheme.colorScheme.primary)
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
        item {
            SwitchRow(
                title = stringResource(R.string.reduce_motion_title),
                note = stringResource(R.string.reduce_motion_note),
                checked = reduceMotion,
                onToggle = onReduceMotionChange,
            )
        }
        item {
            SwitchRow(
                title = stringResource(R.string.enter_sends_title),
                note = stringResource(R.string.enter_sends_note),
                checked = enterSends,
                onToggle = onEnterSendsChange,
            )
        }
        item {
            // Missions: shortcuts to the system screens that decide whether
            // scheduled work can run and notify (item 17).
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.missions_settings_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.missions_settings_note), style = MaterialTheme.typography.bodySmall)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TextButton(onClick = {
                            runCatching {
                                ctx.startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
                            }
                        }) { Text(stringResource(R.string.battery_settings)) }
                        TextButton(onClick = {
                            runCatching {
                                ctx.startActivity(
                                    Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                                        .putExtra(Settings.EXTRA_APP_PACKAGE, ctx.packageName),
                                )
                            }
                        }) { Text(stringResource(R.string.notification_settings)) }
                    }
                }
            }
        }

        // ---- Models & Storage ----
        item { SectionHeader(R.string.section_models_storage) }
        storage?.let { st ->
            item {
                Card(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(stringResource(R.string.storage_limit), style = MaterialTheme.typography.titleMedium)
                        val usedBytes = st.getLong("models_bytes")
                        Text(
                            stringResource(
                                R.string.storage_used,
                                Formatter.formatShortFileSize(ctx, usedBytes),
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
                        // Item 17: a cap below current usage silently blocks
                        // downloads; say so where the user can fix it.
                        if (cap > 0 && cap < usedBytes) {
                            Text(
                                stringResource(R.string.storage_cap_warning),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.error,
                            )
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

        // ---- Voice ----
        item { SectionHeader(R.string.section_voice) }
        item {
            // Voice language for speech recognition (whisper decode + Android
            // fallback) and spoken replies; "auto" follows the UI language.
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
            SwitchRow(
                title = stringResource(R.string.speak_replies_title),
                note = stringResource(R.string.speak_replies_note),
                checked = speakReplies,
                onToggle = onSpeakRepliesChange,
            )
        }

        // ---- About ----
        item { SectionHeader(R.string.section_about) }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(stringResource(R.string.about_title), style = MaterialTheme.typography.titleMedium)
                    Text(
                        stringResource(R.string.app_version, BuildConfig.VERSION_NAME),
                        style = MaterialTheme.typography.bodySmall,
                    )
                    if (coreVersion.isNotEmpty()) {
                        Text(
                            stringResource(R.string.core_version, coreVersion),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    Text(stringResource(R.string.about_ceos), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.about_ceo_ibrahim), style = MaterialTheme.typography.bodyMedium)
                    Text(stringResource(R.string.about_ceo_alaa), style = MaterialTheme.typography.bodyMedium)
                    Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                        TextButton(onClick = { showLicenses = true }) {
                            Text(stringResource(R.string.licenses_title))
                        }
                        TextButton(onClick = { showTerms = true }) {
                            Text(stringResource(R.string.terms_link))
                        }
                    }
                }
            }
        }
        item { Text("", Modifier.padding(bottom = 24.dp)) }
    }

    if (languageDialog) {
        AlertDialog(
            onDismissRequest = { languageDialog = false },
            title = { Text(stringResource(R.string.language_title)) },
            text = {
                Column {
                    val current = readAppLocalePref(ctx)
                    listOf("system", "ar", "en", "tr", "es").forEach { tag ->
                        val label = when (tag) {
                            "system" -> stringResource(R.string.language_system)
                            else -> localeDisplayName(tag)
                        }
                        Row(
                            Modifier.fillMaxWidth().toggleable(
                                value = current == tag,
                                role = Role.RadioButton,
                                onValueChange = {
                                    writeAppLocalePref(ctx, tag)
                                    languageDialog = false
                                    (ctx as? Activity)?.recreate()
                                },
                            ).padding(vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            androidx.compose.material3.RadioButton(
                                selected = current == tag,
                                onClick = null,
                            )
                            Text(label, Modifier.padding(start = 12.dp))
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { languageDialog = false }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
    if (showLicenses) {
        AlertDialog(
            onDismissRequest = { showLicenses = false },
            title = { Text(stringResource(R.string.licenses_title)) },
            text = { Text(stringResource(R.string.licenses_body)) },
            confirmButton = {
                TextButton(onClick = { showLicenses = false }) { Text(stringResource(R.string.close)) }
            },
        )
    }
    if (showTerms) TermsDialog { showTerms = false }
}

@Composable
private fun SectionHeader(titleRes: Int) {
    Text(
        stringResource(titleRes),
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 8.dp),
    )
}

/**
 * A settings switch row as ONE toggleable surface (item 17): tapping
 * anywhere on the row flips it, and accessibility services announce a
 * single switch instead of a text block plus a separate control. The
 * Switch itself takes `onCheckedChange = null` so it is display-only and
 * the row owns the interaction.
 */
@Composable
private fun SwitchRow(
    title: String,
    note: String,
    checked: Boolean,
    enabled: Boolean = true,
    onToggle: (Boolean) -> Unit,
) {
    Card(Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().toggleable(
                value = checked,
                enabled = enabled,
                role = Role.Switch,
                onValueChange = onToggle,
            ).padding(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(title, style = MaterialTheme.typography.titleMedium)
                Text(note, style = MaterialTheme.typography.bodySmall)
            }
            Switch(checked = checked, onCheckedChange = null, enabled = enabled)
        }
    }
}

/** The current UI language, named in its own language ("العربية",
 *  "English", ...); "system" shows the phone's language. */
@Composable
private fun languageDisplayName(): String {
    val ctx = LocalContext.current
    val tag = readAppLocalePref(ctx)
    return if (tag == "system") stringResource(R.string.language_system) else localeDisplayName(tag)
}

private fun localeDisplayName(tag: String): String =
    Locale.forLanguageTag(tag).getDisplayName(Locale.forLanguageTag(tag))
        .replaceFirstChar { if (it.isLowerCase()) it.titlecase(Locale.forLanguageTag(tag)) else it.toString() }
