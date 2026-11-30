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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.selection.toggleable
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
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
    // Item 17b: encrypted backup export/import + delete all data.
    var exportPass by remember { mutableStateOf<String?>(null) }
    var importPass by remember { mutableStateOf<String?>(null) }
    var wipeConfirm by remember { mutableStateOf(false) }
    var dataMessage by remember { mutableStateOf<String?>(null) }
    var pendingExportPass by remember { mutableStateOf<String?>(null) }
    var pendingImportBytes by remember { mutableStateOf<ByteArray?>(null) }
    val exportLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/octet-stream"),
    ) { uri ->
        val pass = pendingExportPass
        pendingExportPass = null
        if (uri != null && pass != null) {
            scope.launch {
                runCatching {
                    val bytes = bridge.exportBackup(pass)
                    ctx.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                        ?: error("cannot open output")
                }.onSuccess { dataMessage = ctx.getString(R.string.export_done) }
                    .onFailure { dataMessage = it.message }
            }
        }
    }
    val importLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            val bytes = runCatching {
                ctx.contentResolver.openInputStream(uri)?.use { it.readBytes() }
            }.getOrNull()
            if (bytes != null) {
                pendingImportBytes = bytes
                importPass = ""
            }
        }
    }

    // Theme spec D17: cap content width on tablets/foldables.
    LazyColumn(
        Modifier.fillMaxWidth().widthIn(max = 640.dp).padding(horizontal = Spacing.lg),
        verticalArrangement = Arrangement.spacedBy(Spacing.md),
    ) {
        item {
            Text(
                stringResource(R.string.tab_settings),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(top = Spacing.lg),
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
        item { ApiHubSection(bridge, strictOffline) }
        item { OnlineSection(bridge, strictOffline) }
        item { SmartHomeSection(bridge) }
        item {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.privacy_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.privacy_body))
                }
            }
        }
        item {
            // Export / restore / delete (item 17): the archive is encrypted
            // with a passphrase the user chooses; models are never included
            // (large, re-downloadable, no personal data).
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.data_title), style = MaterialTheme.typography.titleMedium)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                        TextButton(onClick = { exportPass = "" }) { Text(stringResource(R.string.export_data)) }
                        TextButton(onClick = { importLauncher.launch(arrayOf("*/*")) }) {
                            Text(stringResource(R.string.import_data))
                        }
                        TextButton(onClick = { wipeConfirm = true }) {
                            Text(stringResource(R.string.delete_all_data),
                                color = MaterialTheme.colorScheme.error)
                        }
                    }
                    dataMessage?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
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
                    ).padding(Spacing.lg),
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
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.theme_title), style = MaterialTheme.typography.titleMedium)
                    // FlowRow everywhere chips can outnumber the width: a plain
                    // Row CLIPS on narrow phones (the 4-chip storage row and the
                    // 5-chip voice-language row did - user report 2026-11-28).
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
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
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.S) {
            item {
                // A8: wallpaper-based colors, off by default.
                var dynamicColor by remember { mutableStateOf(readDynamicColorPref(ctx)) }
                SwitchRow(
                    title = stringResource(R.string.dynamic_color_title),
                    note = stringResource(R.string.dynamic_color_note),
                    checked = dynamicColor,
                ) { on ->
                    dynamicColor = on
                    writeDynamicColorPref(ctx, on)
                    (ctx as? Activity)?.recreate()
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
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.missions_settings_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.missions_settings_note), style = MaterialTheme.typography.bodySmall)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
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
                    Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                        Text(stringResource(R.string.storage_limit), style = MaterialTheme.typography.titleMedium)
                        val usedBytes = st.getLong("models_bytes")
                        Text(
                            stringResource(
                                R.string.storage_used,
                                Formatter.formatShortFileSize(ctx, usedBytes),
                            ),
                        )
                        val cap = if (st.isNull("cap_bytes")) 0L else st.getLong("cap_bytes")
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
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
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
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
            // Voice diagnostics: which engine the mic will really use.
            val vctx = androidx.compose.ui.platform.LocalContext.current
            val micOk = vctx.checkSelfPermission(android.Manifest.permission.RECORD_AUDIO) ==
                android.content.pm.PackageManager.PERMISSION_GRANTED
            val pack = remember { VoicePacks.installedPack(vctx) }
            val sysRec = remember { android.speech.SpeechRecognizer.isRecognitionAvailable(vctx) }
            Column(Modifier.padding(horizontal = Spacing.lg, vertical = Spacing.xs)) {
                Text(stringResource(R.string.voice_diag_title), style = MaterialTheme.typography.titleMedium)
                listOf(
                    stringResource(R.string.voice_diag_mic, stringResource(if (micOk) R.string.yes else R.string.no)),
                    stringResource(R.string.voice_diag_pack, pack?.displayName(false) ?: stringResource(R.string.voice_diag_none)),
                    stringResource(R.string.voice_diag_lib, stringResource(if (VoiceEngine.available) R.string.yes else R.string.no)),
                    stringResource(R.string.voice_diag_system, stringResource(if (sysRec) R.string.yes else R.string.no)),
                ).forEach { Text(it, style = MaterialTheme.typography.bodySmall) }
            }
        }
        item {
            // Voice language for speech recognition (whisper decode + Android
            // fallback) and spoken replies; "auto" follows the UI language.
            var voiceLang by remember { mutableStateOf(voiceLanguagePref(ctx)) }
            Card(Modifier.fillMaxWidth()) {
                Column(
                    Modifier.fillMaxWidth().padding(Spacing.lg),
                    verticalArrangement = Arrangement.spacedBy(Spacing.sm),
                ) {
                    Text(stringResource(R.string.voice_language_title), style = MaterialTheme.typography.titleMedium)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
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
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(
                        stringResource(R.string.app_name).uppercase(),
                        style = MaterialTheme.typography.headlineMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Text(stringResource(R.string.about_tagline), style = MaterialTheme.typography.bodyMedium)
                    Text(
                        stringResource(R.string.app_version, BuildConfig.VERSION_NAME),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    if (coreVersion.isNotEmpty()) {
                        Text(
                            stringResource(R.string.core_version, coreVersion),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    androidx.compose.material3.HorizontalDivider()
                    Text(
                        stringResource(R.string.about_ceos),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    val uriHandler = androidx.compose.ui.platform.LocalUriHandler.current
                    @Composable
                    fun FbButton(url: String, descRes: Int) {
                        androidx.compose.material3.IconButton(onClick = { runCatching { uriHandler.openUri(url) } }) {
                            androidx.compose.material3.Icon(
                                androidx.compose.ui.res.painterResource(R.drawable.ic_facebook),
                                contentDescription = stringResource(descRes),
                                tint = androidx.compose.ui.graphics.Color.Unspecified,
                            )
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(stringResource(R.string.about_ceo_ibrahim), style = MaterialTheme.typography.bodyMedium)
                        FbButton("https://www.facebook.com/0XJacks", R.string.about_facebook_ibrahim)
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(stringResource(R.string.about_ceo_alaa), style = MaterialTheme.typography.bodyMedium)
                        FbButton("https://www.facebook.com/profile.php?id=61596153127103", R.string.about_facebook_alaa)
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(stringResource(R.string.fb_card_title), style = MaterialTheme.typography.bodyMedium)
                        FbButton("https://www.facebook.com/profile.php?id=61596644535428", R.string.about_facebook)
                    }
                    androidx.compose.material3.HorizontalDivider()
                    Row(horizontalArrangement = Arrangement.spacedBy(Spacing.lg)) {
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
        item { Text("", Modifier.padding(bottom = Spacing.xl)) }
    }

    if (languageDialog) {
        AlertDialog(
            onDismissRequest = { languageDialog = false },
            title = { Text(stringResource(R.string.language_title)) },
            text = {
                Column(Modifier.verticalScroll(androidx.compose.foundation.rememberScrollState())) {
                    val current = readAppLocalePref(ctx)
                    listOf("system", "ar", "en", "tr", "es", "fr", "de", "ru", "fa", "ur", "id", "pt", "it", "hi", "zh", "ko", "ja", "nl", "pl", "uk", "bn", "vi", "ms", "sw", "el").forEach { tag ->
                        val label = when (tag) {
                            "system" -> stringResource(R.string.language_system)
                            else -> localeDisplayName(tag)
                        }
                        val autoTag = AUTO_TRANSLATED_TAG[tag]
                        Row(
                            Modifier.fillMaxWidth().toggleable(
                                value = current == tag,
                                role = Role.RadioButton,
                                onValueChange = {
                                    writeAppLocalePref(ctx, tag)
                                    languageDialog = false
                                    (ctx as? Activity)?.recreate()
                                },
                            ).padding(vertical = Spacing.md),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            androidx.compose.material3.RadioButton(
                                selected = current == tag,
                                onClick = null,
                            )
                            Text(
                                if (autoTag != null) "$label  ($autoTag)" else label,
                                Modifier.padding(start = Spacing.md),
                            )
                        }
                    }
                    Text(
                        stringResource(R.string.language_unreviewed_note),
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(top = Spacing.md),
                    )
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
    exportPass?.let { pass ->
        var value by remember { mutableStateOf(pass) }
        AlertDialog(
            onDismissRequest = { exportPass = null },
            title = { Text(stringResource(R.string.backup_passphrase_title)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.backup_passphrase_note),
                        style = MaterialTheme.typography.bodySmall)
                    OutlinedTextField(
                        value = value,
                        onValueChange = { value = it },
                        singleLine = true,
                        label = { Text(stringResource(R.string.passphrase_hint)) },
                    )
                }
            },
            confirmButton = {
                TextButton(
                    enabled = value.isNotBlank(),
                    onClick = {
                        exportPass = null
                        pendingExportPass = value
                        exportLauncher.launch("ara-backup.arab")
                    },
                ) { Text(stringResource(R.string.export_data)) }
            },
            dismissButton = {
                TextButton(onClick = { exportPass = null }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
    importPass?.let { pass ->
        var value by remember { mutableStateOf(pass) }
        AlertDialog(
            onDismissRequest = { importPass = null; pendingImportBytes = null },
            title = { Text(stringResource(R.string.backup_passphrase_title)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.restore_passphrase_note),
                        style = MaterialTheme.typography.bodySmall)
                    OutlinedTextField(
                        value = value,
                        onValueChange = { value = it },
                        singleLine = true,
                        label = { Text(stringResource(R.string.passphrase_hint)) },
                    )
                }
            },
            confirmButton = {
                TextButton(
                    enabled = value.isNotBlank(),
                    onClick = {
                        val bytes = pendingImportBytes
                        importPass = null
                        pendingImportBytes = null
                        if (bytes != null) {
                            scope.launch {
                                runCatching { bridge.importBackup(bytes, value) }
                                    .onSuccess {
                                        dataMessage = ctx.getString(R.string.import_done_restart)
                                    }
                                    .onFailure { dataMessage = it.message }
                            }
                        }
                    },
                ) { Text(stringResource(R.string.import_data)) }
            },
            dismissButton = {
                TextButton(onClick = { importPass = null; pendingImportBytes = null }) {
                    Text(stringResource(R.string.cancel))
                }
            },
        )
    }
    if (wipeConfirm) {
        AlertDialog(
            onDismissRequest = { wipeConfirm = false },
            title = { Text(stringResource(R.string.wipe_confirm_title)) },
            text = { Text(stringResource(R.string.wipe_confirm_body)) },
            confirmButton = {
                TextButton(onClick = {
                    wipeConfirm = false
                    scope.launch {
                        runCatching { bridge.wipeData() }
                            .onSuccess { dataMessage = ctx.getString(R.string.wipe_done_restart) }
                            .onFailure { dataMessage = it.message }
                    }
                }) {
                    Text(stringResource(R.string.delete_all_data),
                        color = MaterialTheme.colorScheme.error)
                }
            },
            dismissButton = {
                TextButton(onClick = { wipeConfirm = false }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
    if (showTerms) TermsDialog(onDismiss = { showTerms = false })
}

@Composable
private fun SectionHeader(titleRes: Int) {
    Text(
        stringResource(titleRes),
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = Spacing.sm),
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
            ).padding(Spacing.lg),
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

/** Languages that are machine-translated and not reviewed by a native
 *  speaker, each with the "auto-translated" mark written in that language. */
private val AUTO_TRANSLATED_TAG = mapOf(
    "fr" to "traduit automatiquement",
    "de" to "automatisch übersetzt",
    "ru" to "автоперевод",
    "fa" to "ترجمه خودکار",
    "ur" to "خودکار ترجمہ",
    "id" to "terjemahan otomatis",
    "pt" to "tradução automática",
    "it" to "traduzione automatica",
    "hi" to "स्वचालित अनुवाद",
    "zh" to "机器翻译",
    "ko" to "자동 번역",
    "ja" to "機械翻訳",
    "nl" to "automatisch vertaald",
    "pl" to "tłumaczenie automatyczne",
    "uk" to "автопереклад",
    "bn" to "স্বয়ংক্রিয় অনুবাদ",
    "vi" to "dịch tự động",
    "ms" to "terjemahan automatik",
    "sw" to "tafsiri ya kiotomatiki",
    "el" to "αυτόματη μετάφραση",
)
