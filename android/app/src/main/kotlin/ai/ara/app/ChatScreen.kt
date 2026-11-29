package ai.ara.app

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitLongPressOrCancellation
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.imePadding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.border
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledIconButton
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Icon
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.material3.SmallFloatingActionButton
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.res.painterResource
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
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
    onMoreModels: () -> Unit = {},
    onConnectApi: () -> Unit = {},
    prefillText: String? = null,
    prefillNonce: Int = 0,
    onPrefillConsumed: () -> Unit = {},
    speakReplies: Boolean = false,
    enterSends: Boolean = false,
) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    val bubbles = session.bubbles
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
    fun startMic() {
        if (listening) return
        if (ctx.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            startListening()
        } else {
            micPermissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
        }
    }
    fun stopMic() {
        if (!listening) return
        voiceInput.stop()
        whisperInput.stop()
        listening = false
        hearingNow = false
    }
    fun toggleMic() = if (listening) stopMic() else startMic()
    val haptics = LocalHapticFeedback.current

    // Owner order (2026-11-28): no persona/role chips on the chat screen
    // ("they're just appearance"). The persona system itself stays in the
    // core (default "general"); the store is reachable from More.
    LaunchedEffect(Unit) { session.refreshLoaded(bridge) }
    LaunchedEffect(Unit) { ensureRouterReady(ctx, bridge) }
    LaunchedEffect(Unit) { ensureOnlineReady(ctx, bridge); session.refreshLoaded(bridge) }
    // An "Ask Ara" text-selection prefills the input for review (never
    // sent). Item 13: the nonce re-applies an identical repeated
    // selection, and the text is cleared once consumed so it never
    // re-fills on a later visit.
    LaunchedEffect(prefillText, prefillNonce) {
        if (prefillText != null) {
            session.input = prefillText
            onPrefillConsumed()
        }
    }
    // Scrolling (code-review item 10): jump (no per-token animation), and
    // follow new content ONLY when the user is already at the bottom, so
    // reading earlier messages while a reply streams is never yanked away.
    val chatScope = rememberCoroutineScope()
    val showScrollDown by remember {
        derivedStateOf {
            val info = list.layoutInfo
            val last = info.visibleItemsInfo.lastOrNull()?.index ?: 0
            info.totalItemsCount > 0 && last < info.totalItemsCount - 1
        }
    }
    LaunchedEffect(bubbles.size, session.streaming) {
        val n = bubbles.size + (if (session.streaming != null) 1 else 0)
        if (n <= 0) return@LaunchedEffect
        val info = list.layoutInfo
        val lastVisible = info.visibleItemsInfo.lastOrNull()?.index ?: 0
        if (lastVisible >= info.totalItemsCount - 2) list.scrollToItem(n - 1)
    }

    // The old in-chat header (app name + model status + History / New
    // chat buttons) is gone: the top bar carries those now (controls 2),
    // which also removes the duplicate "Ara" title (item 13).
    val imeVisible = WindowInsets.ime.getBottom(androidx.compose.ui.platform.LocalDensity.current) > 0
    // Theme D18: in landscape the vertical budget is small, so the persona
    // chips and welcome suggestions collapse too; the list keeps the rest
    // (the old in-chat header already moved to the top bar, controls 2).
    val landscape = androidx.compose.ui.platform.LocalConfiguration.current.orientation ==
        android.content.res.Configuration.ORIENTATION_LANDSCAPE
    val compactHeader = imeVisible || landscape
    val emptyChat = session.convId == null && bubbles.isEmpty() && session.streaming == null

    Column(Modifier.fillMaxSize().imePadding()) {
        // Controls 8: a compact strip mirrors any running model download
        // on the Chat screen too (the full progress + notification live
        // in Models / the shade). Shows the paused state when auto-resume
        // is waiting for the network.
        run {
            val downloads = ModelDownloads.get()
            val dl = downloads.active.entries.firstOrNull()
            if (dl != null) {
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = Spacing.lg, vertical = Spacing.xs),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    LinearProgressIndicator(
                        progress = { if (dl.value.total > 0) dl.value.done.toFloat() / dl.value.total else 0f },
                        modifier = Modifier.weight(1f),
                    )
                    Text(
                        stringResource(
                            if (dl.value.waitingForNetwork) R.string.download_paused_no_network
                            else R.string.downloading_generic,
                        ),
                        style = MaterialTheme.typography.labelSmall,
                        modifier = Modifier.padding(start = Spacing.sm),
                    )
                }
            }
        }

        // One-time announcement for the Facebook page. The X (or the back
        // button) closes it for good.
        val fbPrefs = remember { ctx.getSharedPreferences("ara_ui", android.content.Context.MODE_PRIVATE) }
        var fbCardOpen by remember { mutableStateOf(!fbPrefs.getBoolean("fb_card_seen", false)) }
        if (fbCardOpen) {
            val closeFb = { fbCardOpen = false; fbPrefs.edit().putBoolean("fb_card_seen", true).apply() }
            androidx.activity.compose.BackHandler(onBack = closeFb)
            val uriHandler = androidx.compose.ui.platform.LocalUriHandler.current
            androidx.compose.material3.Card(
                Modifier.fillMaxWidth().padding(horizontal = Spacing.lg, vertical = Spacing.sm),
            ) {
                Row(Modifier.padding(Spacing.md), verticalAlignment = Alignment.CenterVertically) {
                    androidx.compose.material3.TextButton(
                        onClick = { uriHandler.openUri("https://www.facebook.com/profile.php?id=61596644535428") },
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.fb_card_title)) }
                    androidx.compose.material3.IconButton(onClick = closeFb) {
                        Text("\u2715", style = MaterialTheme.typography.titleMedium)
                    }
                }
            }
        }

        // Theme spec C14: with a model loaded and no conversation yet, a
        // welcome line and three suggestions that FILL the input (the user
        // still reviews and sends - nothing sends itself).
        if (emptyChat && session.loaded != null && !compactHeader) {
            Column(Modifier.fillMaxWidth().padding(horizontal = Spacing.lg, vertical = Spacing.sm),
                verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                Text(stringResource(R.string.welcome_prompt),
                    style = MaterialTheme.typography.titleMedium)
                listOf(R.string.suggestion_1, R.string.suggestion_2, R.string.suggestion_3).forEach { sgs ->
                    androidx.compose.material3.AssistChip(
                        onClick = { session.input = ctx.getString(sgs) },
                        label = { Text(stringResource(sgs)) },
                    )
                }
            }
        }

        // Controls 3: first-run onboarding - ONE primary action (download
        // the recommended model with inline, cancelable, resumable
        // progress; it loads automatically when done) and a secondary
        // "choose another model".
        AnimatedVisibility(session.loaded == null && emptyChat, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            val downloads = ModelDownloads.get()
            var recommended by remember { mutableStateOf<JSONObject?>(null) }
            var pendingAutoLoad by remember { mutableStateOf<String?>(null) }
            // currentLanguageTag() is @Composable; hoist it out of the effect.
            val langTag = currentLanguageTag()
            LaunchedEffect(Unit) {
                recommended = runCatching {
                    bridge.models("automatic", langTag, session.persona)
                        .getJSONArray("models").objects()
                        .firstOrNull { it.optBoolean("recommended") }
                }.getOrNull()
            }
            // Auto-load the model once its download completes.
            val activeIds = downloads.active.keys.toSet()
            LaunchedEffect(activeIds) {
                val id = pendingAutoLoad
                if (id != null && !downloads.active.containsKey(id)) {
                    pendingAutoLoad = null
                    runCatching { bridge.io { loadModel(id) } }
                    session.refreshLoaded(bridge)
                }
            }
            fun bytes(b: Long) = android.text.format.Formatter.formatShortFileSize(ctx, b)
            Card(Modifier.fillMaxWidth().padding(Spacing.md)) {
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    Text(stringResource(R.string.need_model))
                    val r = recommended
                    val dl = r?.let { downloads.active[it.getString("id")] }
                    when {
                        r == null -> Button(onNeedModel) { Text(stringResource(R.string.choose_model)) }
                        dl != null -> {
                            LinearProgressIndicator(
                                progress = { if (dl.total > 0) dl.done.toFloat() / dl.total else 0f },
                                modifier = Modifier.fillMaxWidth(),
                            )
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text("${bytes(dl.done)} / ${bytes(dl.total)}", Modifier.weight(1f),
                                    style = MaterialTheme.typography.bodySmall)
                                TextButton({ downloads.cancel(r.getString("id")) }) { Text(stringResource(R.string.cancel)) }
                            }
                        }
                        else -> {
                            Button(onClick = {
                                val id = r.getString("id")
                                pendingAutoLoad = id
                                downloads.start(
                                    ctx, id,
                                    r.getJSONObject("install").optLong("bytes", 0),
                                    r.getLong("file_size_bytes"),
                                )
                            }) {
                                Text(stringResource(R.string.download_recommended, bytes(r.getLong("file_size_bytes"))))
                            }
                            TextButton(onNeedModel) { Text(stringResource(R.string.choose_model)) }
                        }
                    }
                }
            }
        }

        Box(Modifier.weight(1f).fillMaxWidth()) {
            val lastAssistantId = bubbles.lastOrNull { !it.fromUser }?.id
            LazyColumn(Modifier.fillMaxSize().padding(horizontal = Spacing.md), state = list,
                verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                items(bubbles, key = { it.id }) { b ->
                    BubbleView(
                        b,
                        isLastAssistant = !b.fromUser && b.id == lastAssistantId,
                        onRegenerate = { session.regenerate(bridge, speakReplies, speechLanguageTag) },
                        onEditResend = { session.editAndResend(b) },
                        onSpeak = { session.voiceOutput.speak(b.text, speechLanguageTag) },
                        modifier = Modifier.animateItem(),
                    )
                }
                session.streaming?.let { s ->
                    item(key = "streaming") {
                        // Item 10: never show a raw <tool_call> tail while
                        // tokens stream in.
                        BubbleView(
                            Bubble.fresh(false, s.substringBefore("<tool_call>").trim().ifEmpty { "…" }),
                            isLastAssistant = false,
                            onRegenerate = {},
                            onEditResend = {},
                            onSpeak = {},
                            streaming = true,
                        )
                    }
                }
            }
            // Controls spec 10: a way back to the live edge while reading
            // history during streaming.
            if (showScrollDown && session.streaming != null) {
                SmallFloatingActionButton(
                    onClick = {
                        chatScope.launch {
                            val n = list.layoutInfo.totalItemsCount
                            if (n > 0) list.animateScrollToItem(n - 1)
                        }
                    },
                    modifier = Modifier.align(Alignment.BottomEnd).padding(Spacing.md),
                ) {
                    Icon(painterResource(R.drawable.ic_arrow_downward),
                        contentDescription = stringResource(R.string.scroll_to_bottom))
                }
            }
        }

        // Item 14 + theme spec A3: the confirmation card is visually
        // DISTINCT - amber tertiary + warning icon, never the brand violet;
        // after Approve it shows the result on the success container until
        // dismissed.
        AnimatedVisibility(session.pending != null || session.lastConfirmResult != null,
            enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            val pending = session.pending != null
            Card(
                Modifier.fillMaxWidth().padding(Spacing.md),
                colors = CardDefaults.cardColors(
                    containerColor = if (pending) MaterialTheme.colorScheme.tertiaryContainer
                        else LocalAraColors.current.successContainer,
                    contentColor = if (pending) MaterialTheme.colorScheme.onTertiaryContainer
                        else LocalAraColors.current.onSuccessContainer,
                ),
            ) {
                Column(Modifier.padding(Spacing.lg), verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    val p = session.pending
                    if (p != null) {
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(Spacing.sm),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(painterResource(R.drawable.ic_warning), contentDescription = null)
                            Text(stringResource(R.string.confirm_title), style = MaterialTheme.typography.titleSmall)
                        }
                        Text(p.getString("summary"))
                        Row(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                            Button({ session.confirm(bridge, true) }) { Text(stringResource(R.string.approve)) }
                            OutlinedButton({ session.pending = null }) { Text(stringResource(R.string.decline)) }
                        }
                    } else {
                        Text(session.lastConfirmResult.orEmpty())
                        Row(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                            TextButton({ session.lastConfirmResult = null }) { Text(stringResource(R.string.close)) }
                        }
                    }
                }
            }
        }
        AnimatedVisibility(session.notice != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
            Text(
                session.notice.orEmpty(),
                color = MaterialTheme.colorScheme.error,
                modifier = Modifier.padding(horizontal = Spacing.md).liveRegionAnnounce(),
            )
        }

        if (prefillText != null) {
            Text(
                stringResource(R.string.process_text_prefill_note),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = Spacing.md),
            )
        }
        // Status line (7g/7h): mic state, the engine that will hear you,
        // and a stop control while a spoken reply plays.
        Row(
            Modifier.fillMaxWidth().padding(horizontal = Spacing.md),
            horizontalArrangement = Arrangement.End,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Controls 2: "New chat" also lives one thumb-reach from the
            // input (and in the history sheet).
            Icon(
                painterResource(R.drawable.ic_add),
                contentDescription = stringResource(R.string.new_chat),
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier
                    .size(32.dp)
                    .clickable { session.openConversation(bridge, null) }
                    .padding(Spacing.xs),
            )
            Spacer(Modifier.weight(1f))
            if (listening) {
                Text(
                    if (hearingNow) voiceListeningLabel else stringResource(R.string.voice_starting),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
                Spacer(Modifier.width(8.dp))
            }
            if (session.speaking) {
                TextButton({ session.voiceOutput.stop() }) {
                    Text(stringResource(R.string.stop_speaking))
                }
            }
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
        // Owner request (2026-11-28): pick the model right here - a
        // compact chip on the input bar opening the local + API dropdown.
        Row(
            Modifier.fillMaxWidth().padding(horizontal = Spacing.md, vertical = Spacing.sm),
            verticalAlignment = Alignment.Bottom,
        ) {
            // Composer look: one rounded, borderless field on a soft
            // surface; the round action button sits next to it.
            androidx.compose.material3.Surface(
                Modifier.weight(1f),
                shape = RoundedCornerShape(26.dp),
                color = MaterialTheme.colorScheme.surfaceVariant,
            ) {
              Column {
                // Model chip lives inside the composer, above the text.
                Row(Modifier.fillMaxWidth().padding(horizontal = Spacing.xs)) {
                    ModelPickerMenu(bridge, onMoreModels, onConnectApi)
                }
            androidx.compose.material3.TextField(
                session.input, { session.input = it }, Modifier.fillMaxWidth().heightIn(min = 52.dp),
                placeholder = { Text(stringResource(R.string.message_hint)) }, maxLines = 5,
                shape = RoundedCornerShape(26.dp),
                colors = androidx.compose.material3.TextFieldDefaults.colors(
                    focusedIndicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                    unfocusedIndicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                    disabledIndicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                    errorIndicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                    focusedContainerColor = androidx.compose.ui.graphics.Color.Transparent,
                    unfocusedContainerColor = androidx.compose.ui.graphics.Color.Transparent,
                ),
                // Controls 1: "Enter sends" setting (default off).
                keyboardOptions = KeyboardOptions(imeAction = if (enterSends) ImeAction.Send else ImeAction.Default),
                keyboardActions = KeyboardActions(onSend = {
                    if (session.loaded != null && session.input.isNotBlank()) {
                        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                        session.send(bridge, speakReplies, speechLanguageTag)
                    }
                }),
            )
              }
            }
            // Controls 1 / item 12: ONE round button, same position in every
            // state: Mic (blank input) / Send (text present) / Stop
            // (generating). Tap the mic to toggle; long-press it for
            // push-to-talk (release to finish).
            val action = inputAction(session.input, session.cancel != null)
            FilledIconButton(
                onClick = when (action) {
                    InputAction.Mic -> ({ /* handled by pushToTalkOrTap */ })
                    InputAction.Send -> ({
                        if (session.loaded != null && session.input.isNotBlank()) {
                            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                            session.send(bridge, speakReplies, speechLanguageTag)
                        }
                    })
                    InputAction.Stop -> ({
                        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                        session.cancel?.cancel()
                    })
                },
                enabled = action != InputAction.Send || session.loaded != null,
                colors = if (action == InputAction.Mic)
                    androidx.compose.material3.IconButtonDefaults.filledTonalIconButtonColors()
                else androidx.compose.material3.IconButtonDefaults.filledIconButtonColors(),
                modifier = Modifier
                    .padding(start = Spacing.sm, bottom = Spacing.xs)
                    .size(48.dp)
                    .then(
                        if (action == InputAction.Mic) Modifier.pushToTalkOrTap(
                            onTap = {
                                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                                toggleMic()
                            },
                            onHoldStart = {
                                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                                startMic()
                            },
                            onHoldEnd = { stopMic() },
                        ) else Modifier,
                    ),
            ) {
                androidx.compose.animation.Crossfade(
                    targetState = action,
                    animationSpec = tween(motionMillis()),
                    label = "inputAction",
                ) { a ->
                    Icon(
                        painterResource(when (a) {
                            InputAction.Mic -> R.drawable.ic_mic
                            InputAction.Send -> R.drawable.ic_send
                            InputAction.Stop -> R.drawable.ic_stop
                        }),
                        contentDescription = when (a) {
                            InputAction.Mic -> voiceInputLabel
                            InputAction.Send -> stringResource(R.string.send)
                            InputAction.Stop -> stringResource(R.string.stop)
                        },
                    )
                }
            }
        }
    }

}

/** Controls spec 1: the single input-bar button's state machine (pure so
 *  JVM tests cover it). */
enum class InputAction { Mic, Send, Stop }

fun inputAction(input: String, generating: Boolean): InputAction = when {
    generating -> InputAction.Stop
    input.isBlank() -> InputAction.Mic
    else -> InputAction.Send
}

/** Tap = toggle, long-press-and-hold = push-to-talk, release to finish
 *  (controls spec 1). */
fun Modifier.pushToTalkOrTap(onTap: () -> Unit, onHoldStart: () -> Unit, onHoldEnd: () -> Unit): Modifier =
    pointerInput(Unit) {
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            val longPress = awaitLongPressOrCancellation(down.id)
            if (longPress != null) {
                onHoldStart()
                waitForUpOrCancellation()
                onHoldEnd()
            } else {
                onTap()
            }
        }
    }

/**
 * One chat bubble (code-review items 9+10, controls spec 4):
 *  - selectable text with basic Markdown rendering (bold, code, bullets);
 *  - NO animateContentSize: the streaming bubble grew pixel by pixel and
 *    janked the whole list;
 *  - actions via a small overflow button (Copy, Share, Regenerate for the
 *    last assistant reply, Edit & resend for user messages, Speak, Delete)
 *    plus a one-tap copy icon under assistant replies. Long-press stays
 *    reserved for text selection, so the two never fight.
 */
@Composable
private fun BubbleView(
    b: Bubble,
    isLastAssistant: Boolean,
    onRegenerate: () -> Unit,
    onEditResend: () -> Unit,
    onSpeak: () -> Unit,
    modifier: Modifier = Modifier,
    streaming: Boolean = false,
) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    var menuOpen by remember { mutableStateOf(false) }

    fun copyText() {
        ctx.getSystemService(ClipboardManager::class.java)
            ?.setPrimaryClip(ClipData.newPlainText("Ara", b.text))
    }

    Column(modifier.fillMaxWidth(), horizontalAlignment = if (b.fromUser) Alignment.End else Alignment.Start) {
        Box {
            // Theme spec C12: user bubble = primaryContainer with a smaller
            // corner on the sender side; assistant bubble = neutral with a
            // 1dp outlineVariant border. Width: min(80%, 560dp) so long
            // replies use the screen instead of a fixed 320dp strip.
            val bubbleShape = RoundedCornerShape(
                topStart = 14.dp, topEnd = 14.dp,
                bottomStart = if (b.fromUser) 14.dp else 4.dp,
                bottomEnd = if (b.fromUser) 4.dp else 14.dp,
            )
            SelectionContainer {
                Column(
                    Modifier
                        .fillMaxWidth(0.8f)
                        .widthIn(max = 560.dp)
                        .background(
                            if (b.fromUser) MaterialTheme.colorScheme.primaryContainer
                            else MaterialTheme.colorScheme.surfaceVariant,
                            bubbleShape)
                        .then(
                            if (b.fromUser) Modifier
                            else Modifier.border(1.dp, MaterialTheme.colorScheme.outlineVariant, bubbleShape),
                        )
                        .padding(Spacing.md)
                        .semantics(mergeDescendants = true) {
                            contentDescription =
                                ctx.getString(if (b.fromUser) R.string.bubble_you_said else R.string.bubble_ara_said) +
                                    ": " + b.text
                        },
                ) { MarkdownText(b.text) }
            }
            if (!streaming) {
                DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                    DropdownMenuItem(text = { Text(stringResource(R.string.copy)) }, onClick = { menuOpen = false; copyText() })
                    DropdownMenuItem(text = { Text(stringResource(R.string.share)) }, onClick = {
                        menuOpen = false
                        val intent = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, b.text)
                        ctx.startActivity(Intent.createChooser(intent, null))
                    })
                    if (!b.fromUser) {
                        DropdownMenuItem(text = { Text(stringResource(R.string.speak)) }, onClick = { menuOpen = false; onSpeak() })
                        if (isLastAssistant) {
                            DropdownMenuItem(text = { Text(stringResource(R.string.regenerate)) }, onClick = { menuOpen = false; onRegenerate() })
                        }
                    } else {
                        DropdownMenuItem(text = { Text(stringResource(R.string.edit_and_resend)) }, onClick = { menuOpen = false; onEditResend() })
                    }
                    DropdownMenuItem(text = { Text(stringResource(R.string.delete)) }, onClick = { menuOpen = false; session.deleteMessage(b) })
                }
            }
        }
        // Routing badge: which model answered (on this phone or a cloud
        // provider), so the user always knows where the text was written.
        if (!b.fromUser && !streaming && b.via != null) {
            val badge = if (b.via.startsWith("cloud:"))
                stringResource(R.string.route_badge, b.via.removePrefix("cloud:"))
            else stringResource(R.string.route_on_device)
            Text(
                badge,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(start = Spacing.sm, top = Spacing.xs),
            )
        }
        if (!streaming) {
            Row {
                if (!b.fromUser) {
                    Icon(
                        painterResource(R.drawable.ic_content_copy),
                        contentDescription = stringResource(R.string.copy),
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier
                            .size(32.dp)
                            .clickable(onClickLabel = null) { copyText() }
                            .padding(Spacing.sm),
                    )
                }
                Icon(
                    painterResource(R.drawable.ic_more_vert),
                    contentDescription = stringResource(R.string.message_actions),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier
                        .size(32.dp)
                        .clickable { menuOpen = true }
                        .padding(Spacing.sm),
                )
            }
        }
    }
}

/** Controls 13 / theme E21: previews of the new chat states. */
@androidx.compose.ui.tooling.preview.Preview(showBackground = true, name = "Bubbles light EN")
@androidx.compose.ui.tooling.preview.Preview(showBackground = true, name = "Bubbles dark AR 1.5x", uiMode = android.content.res.Configuration.UI_MODE_NIGHT_YES, fontScale = 1.5f, locale = "ar")
@Composable
private fun PreviewBubbles() {
    AraTheme {
        Column {
            BubbleView(Bubble.fresh(true, "اختصر لي هذا النص من فضلك"), false, {}, {}, {})
            BubbleView(Bubble.fresh(false, "بالطبع. هذا **ملخص** النص:\n- النقطة الأولى\n- النقطة الثانية\n```\ncode block\n```"), true, {}, {}, {})
        }
    }
}
