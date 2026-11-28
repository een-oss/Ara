package ai.ara.app

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

/**
 * The chat screen. All conversation state and the in-flight send job live
 * in the process-scoped [ChatSession] (code-review item 1): switching tabs
 * or rotating no longer loses the conversation, the input text or a reply
 * being generated — this composable is only a renderer over that state.
 */
@Composable
fun ChatScreen(
    bridge: CoreBridge,
    onNeedModel: () -> Unit,
    prefillText: String? = null,
    speakReplies: Boolean = false,
) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    val bubbles = session.bubbles
    var showHistory by remember { mutableStateOf(false) }
    val arabic = isArabicLocale()
    val list = rememberLazyListState()

    // Voice I/O — the engines belong to the session (created once for the
    // process). The mic button fills the input for the user to review/edit,
    // same as any other prefilled text in this app; it never sends on its own.
    var listening by remember { mutableStateOf(false) }
    val voiceInput = session.voiceInput
    val whisperInput = session.whisperInput
    // Whisper-pack availability is a disk lookup; resolve off the main thread.
    var whisperReady by remember { mutableStateOf(false) }
    var strictOffline by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        whisperReady = withContext(Dispatchers.IO) { whisperInput.isAvailable() }
        strictOffline = runCatching { bridge.io { strictOffline() } }.getOrDefault(false)
    }
    // True from mic start until the engine reports it is actually listening (7g).
    var hearingNow by remember { mutableStateOf(false) }
    val speechLanguageTag = voiceSpeechTag(ctx, arabic)
    val voiceInputLabel = stringResource(R.string.voice_input_label)
    val voiceListeningLabel = stringResource(R.string.voice_listening)
    val voiceNotAvailableMsg = stringResource(R.string.voice_not_available)
    val voiceNoPermissionMsg = stringResource(R.string.voice_no_permission)
    val voiceNoSpeechMsg = stringResource(R.string.voice_no_speech)
    val voiceNetworkMsg = stringResource(R.string.voice_error_network)
    val voiceServerMsg = stringResource(R.string.voice_error_server)
    val voiceLanguageMsg = stringResource(R.string.voice_error_language)
    val voiceOfflineBlockedMsg = stringResource(R.string.voice_offline_blocked)
    val voiceOnDeviceLabel = stringResource(R.string.voice_engine_ondevice)
    val voiceSystemLabel = stringResource(R.string.voice_engine_system)
    // Leaving the screen stops an in-progress listen (the engines themselves
    // stay alive in the session).
    DisposableEffect(Unit) {
        onDispose {
            voiceInput.stop()
            whisperInput.stop()
        }
    }
    fun startListening() {
        // 7f: recognized text is APPENDED to whatever the user already typed.
        val base = session.input.trimEnd()
        fun merged(recognized: String) = if (base.isEmpty()) recognized else "$base $recognized"
        // Engine choice (7c): the whisper pack is fully on-device. Without it,
        // and with strict offline mode ON, SpeechRecognizer (which may need
        // the network) is refused and the user is pointed at the voice pack.
        // See docs/VOICE_DESIGN.md for the honest split.
        val mic: MicInput? = when {
            whisperReady -> whisperInput
            strictOffline -> null
            else -> voiceInput
        }
        if (mic == null) {
            session.notice = voiceOfflineBlockedMsg
            return
        }
        listening = true
        hearingNow = false
        mic.start(
            speechLanguageTag,
            onPartial = { session.input = merged(it) },
            // 7f: an empty final result must not wipe what was typed before.
            onFinal = { text -> if (text.isNotBlank()) session.input = merged(text); listening = false; hearingNow = false },
            onError = { err ->
                listening = false
                hearingNow = false
                session.notice = when (err) {
                    VoiceError.NotAvailable -> voiceNotAvailableMsg
                    VoiceError.NoPermission -> voiceNoPermissionMsg
                    VoiceError.Network -> voiceNetworkMsg
                    VoiceError.Server -> voiceServerMsg
                    VoiceError.LanguageUnsupported -> voiceLanguageMsg
                    VoiceError.NoSpeech, VoiceError.Other -> voiceNoSpeechMsg
                }
            },
            onReady = { hearingNow = true },
        )
    }
    val micPermissionLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) startListening() else session.notice = voiceNoPermissionMsg
    }
    fun onMicTap() {
        if (listening) {
            voiceInput.stop()
            whisperInput.stop()
            listening = false
        } else if (ctx.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            startListening()
        } else {
            micPermissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
        }
    }

    LaunchedEffect(Unit) { session.ensurePersonas(bridge) }
    LaunchedEffect(Unit) { session.refreshLoaded(bridge) }
    // An "Ask Ara" text-selection prefills the input for review (never sent).
    LaunchedEffect(prefillText) {
        if (prefillText != null) session.input = prefillText
    }
    LaunchedEffect(bubbles.size, session.streaming) {
        val n = bubbles.size + (if (session.streaming != null) 1 else 0)
        if (n > 0) list.animateScrollToItem(n - 1)
    }

    Column(Modifier.fillMaxSize().imePadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(stringResource(R.string.app_name), style = MaterialTheme.typography.titleLarge)
                Text(session.loaded?.let {
                    if (it.startsWith("cloud:")) stringResource(R.string.running_cloud, it.removePrefix("cloud:"))
                    else stringResource(R.string.running_locally, it)
                } ?: stringResource(R.string.no_model_loaded),
                    style = MaterialTheme.typography.bodySmall,
                    color = if (session.loaded?.startsWith("cloud:") == true) MaterialTheme.colorScheme.tertiary
                        else MaterialTheme.colorScheme.onSurfaceVariant)
            }
            TextButton({ showHistory = true }) { Text(stringResource(R.string.history)) }
            TextButton({ session.openConversation(bridge, null) }) { Text(stringResource(R.string.new_chat)) }
        }
        if (session.convId == null && session.personas.isNotEmpty()) {
            androidx.compose.foundation.lazy.LazyRow(
                Modifier.fillMaxWidth().padding(horizontal = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                items(session.personas) { p ->
                    androidx.compose.material3.FilterChip(
                        selected = session.persona == p.getString("id"),
                        onClick = { session.persona = p.getString("id") },
                        label = { Text(p.getString(if (arabic) "name_ar" else "name_en")) },
                    )
                }
            }
        }
        HorizontalDivider()

        AnimatedVisibility(session.loaded == null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            Card(Modifier.fillMaxWidth().padding(12.dp)) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.need_model))
                    Button(onNeedModel) { Text(stringResource(R.string.choose_model)) }
                }
            }
        }

        LazyColumn(Modifier.weight(1f).fillMaxWidth().padding(horizontal = 12.dp), state = list,
            verticalArrangement = Arrangement.spacedBy(8.dp)) {
            items(bubbles, key = { it.id }) { BubbleView(it, Modifier.animateItem()) }
            session.streaming?.let { s -> item { BubbleView(Bubble.fresh(false, s.ifEmpty { "…" })) } }
        }

        AnimatedVisibility(session.pending != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            val p = session.pending
            if (p != null) Card(
                Modifier.fillMaxWidth().padding(12.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.tertiaryContainer),
            ) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.confirm_title), style = MaterialTheme.typography.titleSmall)
                    Text(p.getString("summary"))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button({ session.confirm(bridge, true) }) { Text(stringResource(R.string.approve)) }
                        OutlinedButton({ session.pending = null }) { Text(stringResource(R.string.decline)) }
                    }
                }
            }
        }
        AnimatedVisibility(session.notice != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            Text(
                session.notice.orEmpty(),
                color = MaterialTheme.colorScheme.error,
                modifier = Modifier.padding(horizontal = 12.dp).liveRegionAnnounce(),
            )
        }

        if (prefillText != null) {
            Text(
                stringResource(R.string.process_text_prefill_note),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 12.dp),
            )
        }
        Row(Modifier.fillMaxWidth().padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(session.input, { session.input = it }, Modifier.weight(1f),
                placeholder = { Text(stringResource(R.string.message_hint)) }, maxLines = 5)
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier.padding(start = 4.dp),
            ) {
                TextButton(::onMicTap, enabled = session.cancel == null) {
                    // 7g: while the engine is starting, say so instead of
                    // claiming it is already listening.
                    Text(
                        when {
                            !listening -> voiceInputLabel
                            hearingNow -> voiceListeningLabel
                            else -> stringResource(R.string.voice_starting)
                        },
                    )
                }
                // 7g: which engine will hear you - on-device or the device's
                // (possibly networked) speech service.
                Text(
                    when {
                        whisperReady -> voiceOnDeviceLabel
                        voiceInput.onDeviceAvailable() -> voiceOnDeviceLabel
                        else -> voiceSystemLabel
                    },
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            // 7h: a visible stop control while a spoken reply plays.
            if (session.speaking) {
                TextButton({ session.voiceOutput.stop() }) {
                    Text(stringResource(R.string.stop_speaking))
                }
            }
            if (session.cancel != null) OutlinedButton({ session.cancel?.cancel() }, Modifier.padding(start = 8.dp)) {
                Text(stringResource(R.string.stop))
            } else Button(
                { session.send(bridge, speakReplies, speechLanguageTag) },
                Modifier.padding(start = 8.dp),
                enabled = session.loaded != null && session.input.isNotBlank(),
            ) {
                Text(stringResource(R.string.send))
            }
        }
    }

    if (showHistory) HistoryDialog(bridge, onDismiss = { showHistory = false }) { id ->
        showHistory = false
        session.openConversation(bridge, id)
    }
}

@Composable
private fun BubbleView(b: Bubble, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth(), contentAlignment = if (b.fromUser) Alignment.CenterEnd else Alignment.CenterStart) {
        Text(b.text, Modifier
            .widthIn(max = 320.dp)
            .animateContentSize(tween(motionMillis()))
            .background(
                if (b.fromUser) MaterialTheme.colorScheme.primaryContainer
                else MaterialTheme.colorScheme.surfaceVariant,
                RoundedCornerShape(14.dp))
            .padding(10.dp))
    }
}

@Composable
private fun HistoryDialog(bridge: CoreBridge, onDismiss: () -> Unit, onOpen: (String) -> Unit) {
    val scope = androidx.compose.runtime.rememberCoroutineScope()
    var items by remember { mutableStateOf(emptyList<JSONObject>()) }
    var query by rememberSaveable { mutableStateOf("") }
    var confirmDelete by remember { mutableStateOf<JSONObject?>(null) }
    var reload by remember { mutableStateOf(0) }
    LaunchedEffect(reload) { items = bridge.conversations().objects() }
    val shown = remember(items, query) {
        if (query.isBlank()) items else items.filter { it.getString("title").contains(query, ignoreCase = true) }
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = { TextButton(onDismiss) { Text(stringResource(R.string.close)) } },
        title = { Text(stringResource(R.string.history)) },
        text = {
            Column {
                if (items.size > 5) OutlinedTextField(
                    query, { query = it }, Modifier.fillMaxWidth(),
                    placeholder = { Text(stringResource(R.string.search_conversations)) }, singleLine = true,
                )
                if (shown.isEmpty()) Text(stringResource(R.string.no_conversations))
                LazyColumn {
                    items(shown, key = { it.getString("id") }) { c ->
                        Row(
                            Modifier.fillMaxWidth().animateItem().clickable { onOpen(c.getString("id")) }
                                .padding(vertical = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(c.getString("title"), Modifier.weight(1f))
                            TextButton({ confirmDelete = c }) { Text(stringResource(R.string.delete)) }
                        }
                    }
                }
            }
        },
    )

    confirmDelete?.let { c ->
        AlertDialog(
            onDismissRequest = { confirmDelete = null },
            title = { Text(stringResource(R.string.delete_conversation_title)) },
            text = { Text(stringResource(R.string.delete_conversation_body)) },
            confirmButton = {
                Button({
                    confirmDelete = null
                    scope.launch { bridge.io { deleteConversation(c.getString("id")) }; reload++ }
                }) { Text(stringResource(R.string.delete)) }
            },
            dismissButton = { TextButton({ confirmDelete = null }) { Text(stringResource(R.string.decline)) } },
        )
    }
}
