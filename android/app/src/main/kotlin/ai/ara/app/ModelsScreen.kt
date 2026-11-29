@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class, androidx.compose.material3.ExperimentalMaterial3Api::class)
package ai.ara.app

import android.text.format.Formatter
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import uniffi.ara_ffi.CancelHandle
import uniffi.ara_ffi.FfiException
import java.util.Locale

/**
 * The on-device model catalog. Review item 15 + controls spec 6:
 *  - one PRIMARY action per card (Download/Resume/Use); Benchmark and
 *    Delete live in a "more" menu;
 *  - a single "Best for your phone" card first; other models under an
 *    expandable "All models"; incompatible ones under a collapsed
 *    "Not suitable for this device";
 *  - a plain-language fit badge (excellent/good/slow); the technical
 *    numbers (quantization, tokens/sec, memory) hide behind "Details";
 *  - no dead AssistChip buttons - static info is plain text so TalkBack
 *    does not announce buttons that do nothing;
 *  - screen errors surface as a Snackbar with Retry, not red text at the
 *    top of a long list;
 *  - strict offline and thermal-throttle notices explain themselves;
 *  - the voice-pack section sits above the long model list.
 */
@Composable
fun ModelsScreen(bridge: CoreBridge) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var mode by remember { mutableStateOf("automatic") }
    var persona by remember { mutableStateOf("general") }
    var personas by remember { mutableStateOf(emptyList<JSONObject>()) }
    val arabic = isArabicLocale()
    var data by remember { mutableStateOf<JSONObject?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf<String?>(null) }
    var refresh by remember { mutableIntStateOf(0) }
    var strictOffline by remember { mutableStateOf(false) }
    // Downloads live in the process-scoped holder (code-review item 1):
    // leaving this tab no longer orphans a running download.
    val downloads = ModelDownloads.get()
    DisposableEffect(Unit) {
        downloads.onChanged = { refresh++ }
        onDispose { downloads.onChanged = null }
    }
    val lang = currentLanguageTag()
    var confirmDelete by remember { mutableStateOf<String?>(null) }
    var benchmarkCancel by remember { mutableStateOf<CancelHandle?>(null) }
    val snackbar = remember { SnackbarHostState() }
    val retryLabel = stringResource(R.string.voice_retry)

    LaunchedEffect(Unit) { personas = bridge.personas() }
    LaunchedEffect(Unit) { strictOffline = runCatching { bridge.io { strictOffline() } }.getOrDefault(false) }
    LaunchedEffect(mode, persona, refresh) {
        error = null
        data = runCatching { bridge.models(mode, lang, persona) }
            .onFailure { error = (it as? FfiException)?.message ?: it.toString() }
            .getOrNull()
    }
    // Item 15: errors surface as a Snackbar with a Retry action.
    val shownError = error ?: downloads.lastError
    LaunchedEffect(shownError) {
        if (shownError != null) {
            val result = snackbar.showSnackbar(shownError, actionLabel = retryLabel)
            if (result == SnackbarResult.ActionPerformed) {
                downloads.lastError = null
                refresh++
            }
        }
    }

    fun bytes(b: Long) = Formatter.formatShortFileSize(ctx, b)
    fun act(id: String, block: suspend () -> Unit) = scope.launch {
        busy = id
        error = null
        try {
            block()
        } catch (e: Exception) {
            error = e.rethrowIfCancellation().message ?: e.toString()
        }
        busy = null
        refresh++
    }

    Box {
        LazyColumn(
            Modifier.fillMaxWidth().widthIn(max = 640.dp).padding(horizontal = Spacing.lg),
            verticalArrangement = Arrangement.spacedBy(Spacing.md),
        ) {
            item {
                Text(stringResource(R.string.models_title), style = MaterialTheme.typography.headlineSmall,
                    modifier = Modifier.padding(top = Spacing.lg))
            }
            data?.optJSONObject("device")?.let { d ->
                item {
                    Card(Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                            Text(stringResource(R.string.title_device), style = MaterialTheme.typography.titleMedium)
                            Text(stringResource(R.string.device_line,
                                bytes(d.getLong("available_ram_bytes")), bytes(d.getLong("total_ram_bytes")),
                                d.getInt("cpu_cores"), d.getString("arch")))
                            val st = data!!.getJSONObject("storage")
                            Text(stringResource(R.string.storage_line,
                                bytes(st.getLong("free_bytes")), bytes(st.getLong("models_bytes"))))
                        }
                    }
                }
            }
            // Item 15: strict offline blocks downloads - say so where the
            // downloads live, with the reason.
            if (strictOffline) {
                item {
                    Card(Modifier.fillMaxWidth()) {
                        Text(
                            stringResource(R.string.models_offline_banner),
                            Modifier.padding(Spacing.lg),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }
            // Item 15: a thermally throttled phone explains slow runs.
            data?.optJSONObject("device")?.optString("thermal")?.takeIf {
                it == "severe" || it == "critical"
            }?.let {
                item {
                    Card(Modifier.fillMaxWidth()) {
                        Text(
                            stringResource(R.string.models_thermal_notice),
                            Modifier.padding(Spacing.lg),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }
            }

            val rows = data?.optJSONArray("models")?.objects().orEmpty()
            val recommendedRow = rows.firstOrNull { it.optBoolean("recommended") && it.optJSONObject("candidate") != null }
            val others = rows.filter { it != recommendedRow && it.optJSONObject("candidate") != null }
            val unsuitable = rows.filter { it.optJSONObject("candidate") == null }

            // Controls 6: ONE "Best for your phone" card with a one-tap action.
            if (recommendedRow != null) {
                item(key = "best") {
                    Column(verticalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                        Text(stringResource(R.string.best_for_phone), style = MaterialTheme.typography.titleMedium)
                        ModelCard(
                            recommendedRow, bridge, downloads, busy, benchmarkCancel, bytes = ::bytes,
                            onBusyChange = { busy = it },
                            onBenchmarkCancelChange = { benchmarkCancel = it },
                            onDelete = { confirmDelete = it },
                            act = ::act,
                        )
                    }
                }
            }

            // Item 15: the voice-pack section sits above the long list.
            item(key = "voice") { VoicePacksCard(ctx, arabic, refresh, onRefresh = { refresh++ }, bytes = ::bytes) }

            // Controls 6: the rest of the catalog behind an expander.
            if (others.isNotEmpty()) {
                item(key = "all-models") {
                    var expanded by remember { mutableStateOf(false) }
                    Column {
                        Row(
                            Modifier.fillMaxWidth().clickable { expanded = !expanded }.padding(vertical = Spacing.sm),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(stringResource(R.string.all_models), Modifier.weight(1f),
                                style = MaterialTheme.typography.titleMedium)
                            Icon(painterResource(R.drawable.ic_arrow_downward), contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        if (expanded) {
                            Column(verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
                                others.forEach { m ->
                                    ModelCard(
                                        m, bridge, downloads, busy, benchmarkCancel, bytes = ::bytes,
                                        onBusyChange = { busy = it },
                                        onBenchmarkCancelChange = { benchmarkCancel = it },
                                        onDelete = { confirmDelete = it },
                                        act = ::act,
                                    )
                                }
                            }
                        }
                    }
                }
            }

            // Controls 6: incompatible models collapsed, with the reason.
            if (unsuitable.isNotEmpty()) {
                item(key = "unsuitable") {
                    var expanded by remember { mutableStateOf(false) }
                    Column {
                        Row(
                            Modifier.fillMaxWidth().clickable { expanded = !expanded }.padding(vertical = Spacing.sm),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(stringResource(R.string.not_suitable_section), Modifier.weight(1f),
                                style = MaterialTheme.typography.titleMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant)
                            Text("${unsuitable.size}", color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        if (expanded) {
                            Column(verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
                                unsuitable.forEach { m ->
                                    Card(Modifier.fillMaxWidth()) {
                                        Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                                            Text(m.getString("display_name"), style = MaterialTheme.typography.titleSmall)
                                            Text(
                                                stringResource(R.string.not_suitable) + ": " +
                                                    reason(m.getJSONObject("excluded")),
                                                style = MaterialTheme.typography.bodySmall,
                                                color = MaterialTheme.colorScheme.error,
                                            )
                                            val ex = m.getJSONObject("excluded")
                                            // Slightly too big for the memory rule (up to 25% over): allow it with a warning.
                                            if (ex.getString("reason") == "insufficient_memory" &&
                                                ex.getLong("required") <= (ex.getLong("budget") * 1.25).toLong()
                                            ) {
                                                StretchAction(m, bridge, downloads, busy, bytes = ::bytes, act = ::act)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Controls 6: mode/persona pickers move into "Advanced".
            item(key = "advanced") {
                var expanded by remember { mutableStateOf(false) }
                Column {
                    Row(
                        Modifier.fillMaxWidth().clickable { expanded = !expanded }.padding(vertical = Spacing.sm),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.advanced), Modifier.weight(1f),
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Icon(painterResource(R.drawable.ic_arrow_downward), contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (expanded) {
                        Column(verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                                listOf("automatic" to R.string.mode_auto, "quality" to R.string.mode_quality,
                                    "speed" to R.string.mode_speed).forEach { (m, label) ->
                                    FilterChip(selected = mode == m, onClick = { mode = m },
                                        label = { Text(stringResource(label)) })
                                }
                            }
                            Text(stringResource(R.string.recommend_for), style = MaterialTheme.typography.labelLarge)
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                                personas.forEach { p ->
                                    FilterChip(selected = persona == p.getString("id"),
                                        onClick = { persona = p.getString("id") },
                                        label = { Text(p.getString(if (arabic) "name_ar" else "name_en")) })
                                }
                            }
                        }
                    }
                }
            }

            if (data == null && error == null) item { LinearProgressIndicator(Modifier.fillMaxWidth()) }
            item {
                Text(stringResource(R.string.models_note), style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(bottom = Spacing.xl))
            }
        }
        SnackbarHost(snackbar, Modifier.align(Alignment.BottomCenter))
    }

    confirmDelete?.let { id ->
        AlertDialog(
            onDismissRequest = { confirmDelete = null },
            title = { Text(stringResource(R.string.delete_model_title)) },
            text = { Text(stringResource(R.string.delete_model_body)) },
            confirmButton = {
                Button(
                    onClick = {
                        confirmDelete = null
                        act(id) { bridge.io { deleteModel(id) } }
                    },
                    colors = androidx.compose.material3.ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.error,
                        contentColor = MaterialTheme.colorScheme.onError,
                    ),
                ) { Text(stringResource(R.string.delete)) }
            },
            dismissButton = { TextButton({ confirmDelete = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

/**
 * One model card (controls 6): a plain fit badge, technical details behind
 * an expander, ONE primary action, and a "more" menu for Benchmark/Delete.
 * Static info is plain text, never a dead chip (item 15 - TalkBack).
 */
@Composable
private fun ModelCard(
    m: JSONObject,
    bridge: CoreBridge,
    downloads: ModelDownloads,
    busy: String?,
    benchmarkCancel: CancelHandle?,
    bytes: (Long) -> String,
    onBusyChange: (String?) -> Unit,
    onBenchmarkCancelChange: (CancelHandle?) -> Unit,
    onDelete: (String) -> Unit,
    act: (String, suspend () -> Unit) -> Unit,
) {
    val id = m.getString("id")
    val cand = m.optJSONObject("candidate")
    val installed = m.getJSONObject("install").getString("state") == "installed"
    val partial = m.getJSONObject("install").optLong("bytes", 0)
    val dl = downloads.active[id]
    var detailsOpen by remember { mutableStateOf(false) }
    var menuOpen by remember { mutableStateOf(false) }
    val ctx = LocalContext.current
    // Non-null while the metered-connection download warning shows (item 16).
    var confirmMetered by remember { mutableStateOf<Long?>(null) }

    Card(
        Modifier.fillMaxWidth(),
        colors = if (m.optBoolean("recommended")) CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.primaryContainer) else CardDefaults.cardColors(),
    ) {
        Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(m.getString("display_name"), style = MaterialTheme.typography.titleMedium)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                        if (m.optBoolean("recommended")) {
                            Text(stringResource(R.string.recommended),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.primary)
                        }
                        if (m.optBoolean("loaded")) {
                            Text(stringResource(R.string.in_use),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.primary)
                        }
                        // Plain-language fit badge (item 15 / controls 6).
                        if (cand != null) {
                            val badge = fitBadge(cand.getDouble("estimated_tokens_per_sec"))
                            Text(
                                stringResource(
                                    when (badge) {
                                        0 -> R.string.fit_excellent
                                        1 -> R.string.fit_good
                                        else -> R.string.fit_slow
                                    },
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = when (badge) {
                                    0 -> MaterialTheme.colorScheme.primary
                                    2 -> MaterialTheme.colorScheme.error
                                    else -> MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            )
                        }
                    }
                }
                // "More" menu: Benchmark / Delete (controls 6).
                if (installed) {
                    Box {
                        Icon(
                            painterResource(R.drawable.ic_more_vert),
                            contentDescription = stringResource(R.string.message_actions),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.clickable { menuOpen = true }.padding(Spacing.sm),
                        )
                        DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                            if (m.optBoolean("loaded")) {
                                DropdownMenuItem(text = { Text(stringResource(R.string.benchmark)) }, onClick = {
                                    menuOpen = false
                                    val handle = CancelHandle()
                                    onBenchmarkCancelChange(handle)
                                    act(id) {
                                        try {
                                            bridge.io { benchmarkLoaded(handle) }
                                        } finally {
                                            onBenchmarkCancelChange(null)
                                        }
                                    }
                                })
                            }
                            DropdownMenuItem(
                                text = { Text(stringResource(R.string.delete)) },
                                onClick = { menuOpen = false; onDelete(id) },
                            )
                        }
                    }
                }
            }
            // Technical details behind "Details" (no jargon by default).
            Row(
                Modifier.clickable { detailsOpen = !detailsOpen },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.details), style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                Icon(painterResource(R.drawable.ic_arrow_downward), contentDescription = null,
                    tint = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (detailsOpen && cand != null) {
                val tps = cand.getDouble("estimated_tokens_per_sec")
                Text(
                    m.getString("quantization") + " · " + m.getString("license") + " · " +
                        bytes(m.getLong("file_size_bytes")),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                // Item 21: Latin/number arguments get Bidi isolation so they
                // never scramble the surrounding Arabic (same rule as B13).
                val bidi = android.text.BidiFormatter.getInstance()
                Text(stringResource(
                    if (cand.getBoolean("estimated")) R.string.fit_estimated else R.string.fit_measured,
                    bidi.unicodeWrap(bytes(cand.getLong("required_memory_bytes"))),
                    bidi.unicodeWrap(String.format(Locale.US, "%.0f", tps))),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (dl != null) {
                LinearProgressIndicator(
                    progress = { if (dl.total > 0) dl.done.toFloat() / dl.total else 0f },
                    modifier = Modifier.fillMaxWidth())
                Text("${bytes(dl.done)} / ${bytes(dl.total)}", style = MaterialTheme.typography.bodySmall)
            }
            // Item 15: loading a model reports progress, not silence.
            if (busy == id) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    LinearProgressIndicator(Modifier.weight(1f))
                    Spacer(Modifier.width(8.dp))
                    Text(stringResource(R.string.loading_model), style = MaterialTheme.typography.bodySmall)
                }
            }
            // ONE primary action per card.
            when {
                dl != null -> OutlinedButton({ downloads.cancel(id) }) { Text(stringResource(R.string.cancel)) }
                installed && !m.optBoolean("loaded") -> Button(enabled = busy == null, onClick = {
                    act(id) { bridge.io { loadModel(id) } }
                }) { Text(stringResource(R.string.use_model)) }
                !installed && cand != null -> Button(onClick = {
                    // Wi-Fi/metered warning (item 16): ask before pulling
                    // hundreds of MB over mobile data.
                    val size = m.getLong("file_size_bytes")
                    val cm = ctx.getSystemService(android.net.ConnectivityManager::class.java)
                    if (cm?.isActiveNetworkMetered == true) confirmMetered = size
                    else downloads.start(ctx, id, partial, size)
                }) {
                    Text(stringResource(if (partial > 0) R.string.resume else R.string.download))
                }
                else -> {}
            }
        }
        confirmMetered?.let { size ->
            AlertDialog(
                onDismissRequest = { confirmMetered = null },
                title = { Text(stringResource(R.string.metered_download_title)) },
                text = { Text(stringResource(R.string.metered_download_body, bytes(size))) },
                confirmButton = {
                    TextButton(onClick = {
                        confirmMetered = null
                        downloads.start(ctx, id, partial, size)
                    }) { Text(stringResource(R.string.download_anyway)) }
                },
                dismissButton = {
                    TextButton(onClick = { confirmMetered = null }) {
                        Text(stringResource(R.string.cancel))
                    }
                },
            )
        }
    }
}

@Composable
private fun reason(e: JSONObject): String = when (e.getString("reason")) {
    "insufficient_memory" -> stringResource(R.string.why_memory)
    "insufficient_storage" -> stringResource(R.string.why_storage)
    "unsupported_language" -> stringResource(R.string.why_language)
    "context_too_large" -> stringResource(R.string.why_context)
    "unstable_on_device" -> stringResource(R.string.why_unstable)
    else -> e.getString("reason")
}

/** Per-pack UI state for the Models screen voice section (review item 8):
 *  resolved off the main thread so composition never does disk I/O (8f). */
private data class VoicePackUi(
    val pack: VoicePack,
    val installed: Boolean,
    val verified: Boolean,
    val partial: Long,
)

/** Plain-language fit badge from the core's estimated tokens/sec
 *  (item 15 / controls 6): 0 excellent, 1 good, 2 slow. Pure + tested. */
fun fitBadge(estimatedTps: Double): Int = when {
    estimatedTps >= 15.0 -> 0
    estimatedTps >= 8.0 -> 1
    else -> 2
}

/** The offline voice-pack section (review item 8), extracted so it can sit
 *  above the model list (item 15). */
@Composable
private fun VoicePacksCard(
    ctx: android.content.Context,
    arabic: Boolean,
    refresh: Int,
    onRefresh: () -> Unit,
    bytes: (Long) -> String,
) {
    val scope = rememberCoroutineScope()
    val voiceStates by produceState(initialValue = emptyList<VoicePackUi>(), refresh) {
        value = withContext(Dispatchers.IO) {
            runCatching { VoicePacks.catalog(ctx) }.getOrDefault(emptyList()).map { p ->
                VoicePackUi(
                    pack = p,
                    installed = VoicePacks.isInstalled(ctx, p),
                    verified = VoicePacks.isVerified(ctx, p),
                    partial = VoicePacks.partialBytes(ctx, p),
                )
            }
        }
    }
    val voiceDl = remember { mutableStateMapOf<String, Pair<Long, Long>>() }
    val voiceCancel = remember { mutableStateMapOf<String, Boolean>() }
    val voiceErrors = remember { mutableStateMapOf<String, String>() }
    var voiceDeleteTarget by remember { mutableStateOf<VoicePackUi?>(null) }
    if (voiceStates.isEmpty()) return

    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
            Text(stringResource(R.string.voice_section_title), style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.voice_section_note), style = MaterialTheme.typography.bodySmall)
            Text(
                stringResource(R.string.voice_device_lang, java.util.Locale.getDefault().displayLanguage),
                style = MaterialTheme.typography.bodySmall,
            )
            voiceStates.forEach { s ->
                val p = s.pack
                val dl = voiceDl[p.id]
                val packError = voiceErrors[p.id]
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                    Text(p.displayName(arabic) +
                        (if (p.recommended) " " + stringResource(R.string.voice_recommended) else ""),
                        style = MaterialTheme.typography.bodyLarge)
                    Text(bytes(p.sizeBytes), style = MaterialTheme.typography.bodySmall)
                    when {
                        dl != null -> {
                            Text(stringResource(R.string.voice_state_downloading),
                                style = MaterialTheme.typography.bodySmall)
                            LinearProgressIndicator(
                                progress = { if (dl.second > 0) dl.first.toFloat() / dl.second else 0f },
                                modifier = Modifier.fillMaxWidth(),
                            )
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                                Text("${bytes(dl.first)} / ${bytes(dl.second)}",
                                    style = MaterialTheme.typography.bodySmall)
                                TextButton({ voiceCancel[p.id] = true }) {
                                    Text(stringResource(R.string.cancel))
                                }
                            }
                        }
                        s.installed -> {
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                                Text(
                                    if (s.verified) stringResource(R.string.voice_downloaded_verified)
                                    else stringResource(R.string.voice_installed),
                                    color = MaterialTheme.colorScheme.primary,
                                    style = MaterialTheme.typography.bodySmall)
                                TextButton({ voiceDeleteTarget = s }) {
                                    Text(stringResource(R.string.delete))
                                }
                            }
                        }
                        else -> {
                            Text(stringResource(R.string.voice_state_not_downloaded),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant)
                            if (packError != null) {
                                Text(packError, style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.error)
                            }
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                                OutlinedButton({
                                    voiceCancel[p.id] = false
                                    voiceErrors.remove(p.id)
                                    scope.launch {
                                        try {
                                            withContext(Dispatchers.IO) {
                                                VoicePacks.download(ctx, p,
                                                    onProgress = { d, t -> voiceDl[p.id] = d to t },
                                                    cancel = { voiceCancel[p.id] == true })
                                            }
                                        } catch (e: VoicePacks.RetryLater) {
                                            voiceErrors[p.id] =
                                                ctx.getString(R.string.voice_retry_in, e.waitSeconds) +
                                                if (e.suggestNetworkChange)
                                                    " " + ctx.getString(R.string.voice_network_suggestion)
                                                else ""
                                        } catch (e: Exception) {
                                            voiceErrors[p.id] = e.message ?: e.toString()
                                        }
                                        voiceDl.remove(p.id)
                                        onRefresh()
                                    }
                                }) {
                                    Text(
                                        if (packError != null) stringResource(R.string.voice_retry)
                                        else stringResource(R.string.voice_download_with_size, bytes(p.sizeBytes)),
                                    )
                                }
                            }
                            if (s.partial > 0) Text(stringResource(R.string.voice_partial, bytes(s.partial)),
                                style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
            }
        }
    }
    // 8g: deleting a voice pack asks first: name, size, and the
    // re-download consequence.
    voiceDeleteTarget?.let { target ->
        AlertDialog(
            onDismissRequest = { voiceDeleteTarget = null },
            title = { Text(stringResource(R.string.voice_delete_confirm_title)) },
            text = {
                Text(stringResource(
                    R.string.voice_delete_confirm_body,
                    target.pack.displayName(arabic),
                    bytes(target.pack.sizeBytes),
                ))
            },
            confirmButton = {
                TextButton({
                    voiceDeleteTarget = null
                    scope.launch {
                        withContext(Dispatchers.IO) { VoicePacks.delete(ctx, target.pack) }
                        onRefresh()
                    }
                }) { Text(stringResource(R.string.delete)) }
            },
            dismissButton = {
                TextButton({ voiceDeleteTarget = null }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
}

/** A model up to 25% over the memory rule: download or use it only after a
 *  clear warning (slow, may close the app). Far larger ones stay blocked. */
@Composable
private fun StretchAction(
    m: JSONObject,
    bridge: CoreBridge,
    downloads: ModelDownloads,
    busy: String?,
    bytes: (Long) -> String,
    act: (String, suspend () -> Unit) -> Unit,
) {
    val id = m.getString("id")
    val ctx = LocalContext.current
    val installed = m.getJSONObject("install").getString("state") == "installed"
    val partial = m.getJSONObject("install").optLong("bytes", 0)
    val size = m.getLong("file_size_bytes")
    val dl = downloads.active[id]
    var ask by remember { mutableStateOf(false) }
    Text(stringResource(R.string.stretch_note), style = MaterialTheme.typography.bodySmall)
    when {
        dl != null -> OutlinedButton({ downloads.cancel(id) }) { Text(stringResource(R.string.cancel)) }
        installed && !m.optBoolean("loaded") ->
            OutlinedButton(enabled = busy == null, onClick = { ask = true }) { Text(stringResource(R.string.stretch_use)) }
        !installed -> OutlinedButton(onClick = { ask = true }) { Text(stringResource(R.string.stretch_download)) }
        else -> {}
    }
    if (ask) {
        AlertDialog(
            onDismissRequest = { ask = false },
            title = { Text(stringResource(R.string.stretch_title)) },
            text = { Text(stringResource(R.string.stretch_body, bytes(size))) },
            confirmButton = {
                TextButton(onClick = {
                    ask = false
                    if (installed) act(id) { bridge.io { loadModel(id) } }
                    else downloads.start(ctx, id, partial, size)
                }) { Text(stringResource(R.string.stretch_confirm)) }
            },
            dismissButton = { TextButton(onClick = { ask = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}
