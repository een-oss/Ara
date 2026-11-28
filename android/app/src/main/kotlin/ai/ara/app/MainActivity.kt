package ai.ara.app

import android.Manifest
import android.content.ComponentCallbacks2
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedButton
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.IconButton
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import java.util.Locale

/** A startup failure as the error screen shows it: the technical message,
 *  plus whether it is the recoverable Keystore-invalidation case
 *  (code-review item 6b). */
private data class StartupFailure(val message: String, val keyInvalidated: Boolean)

private class StartupTimeoutException : Exception()

/** Ceiling for opening the on-disk store before the error screen takes over
 *  from the splash (code-review item 6d). */
private const val STARTUP_TIMEOUT_MS = 10_000L

class MainActivity : ComponentActivity() {
    /** Applies the in-app language choice before anything reads resources. */
    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(wrapWithAppLocale(newBase))
    }

    /** Keeps Android's native splash on screen until [CoreBridge] has opened
     *  its on-disk store, so the first Compose frame is already usable
     *  instead of showing an empty window while that I/O runs. */
    private var coreReady = false

    /** Latest "Ask Ara" text-selection payload, observed by the Compose
     *  tree. A plain `val` captured once in `onCreate` would miss a second
     *  "Ask Ara" tap while Ara is already running: `singleTask` (manifest)
     *  reuses this same Activity instance via [onNewIntent] instead of
     *  creating a new one, so the value has to be reactive, not one-shot. */
    private var prefillText by mutableStateOf<String?>(null)
    // Item 13: an identical text selected twice in a row must still
    // re-apply, so a nonce retriggers the effect even when the text itself
    // did not change.
    private var prefillNonce by mutableIntStateOf(0)

    override fun onCreate(savedInstanceState: Bundle?) {
        val splash = installSplashScreen()
        splash.setKeepOnScreenCondition { !coreReady }
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        prefillText = processTextFrom(intent)
        // Read any crash report persisted by the previous launch. The
        // error screen shows this to the user along with a copy button —
        // the file is cleared once they tap "Try again" so the next launch
        // starts fresh rather than re-surfacing an old crash forever.
        // A crash report from the PREVIOUS session no longer blocks startup
        // (code-review item 6c): it shows as a dismissible banner inside the
        // running app instead. Only a failure of THIS launch opens the error
        // screen.
        val lastCrash = CrashReporter.read(this)
        setContent {
            var themeMode by remember { mutableStateOf(readThemeModePref(this@MainActivity)) }
            AraTheme(themeMode) {
                var bridge by remember { mutableStateOf<CoreBridge?>(null) }
                var startupFailure by remember { mutableStateOf<StartupFailure?>(null) }
                var retry by remember { mutableIntStateOf(0) }
                LaunchedEffect(retry) {
                    // Catching `Throwable`, not `Exception`: a native-library
                    // load failure (e.g. no matching ABI for this device,
                    // the real cause found 2026-11-26 on a 32-bit-only
                    // tablet) surfaces as `UnsatisfiedLinkError`/
                    // `ExceptionInInitializerError`, both `Error` subtypes a
                    // bare `catch (e: Exception)` would miss entirely —
                    // leaving this coroutine's exception uncaught, which
                    // crashes the whole app with no on-screen explanation.
                    try {
                        bridge = withTimeoutOrNull(STARTUP_TIMEOUT_MS) {
                            CoreBridge.getAsync(this@MainActivity)
                        } ?: throw StartupTimeoutException()
                    } catch (t: Throwable) {
                        startupFailure = StartupFailure(
                            if (t is StartupTimeoutException) {
                                getString(R.string.startup_timeout)
                            } else {
                                "${t::class.java.simpleName}: ${t.message ?: "unknown startup error"}"
                            },
                            keyInvalidated = generateSequence(t as Throwable?) { it.cause }
                                .any { it is ConversationKeyInvalidatedException },
                        )
                    } finally {
                        coreReady = true
                    }
                }
                val b = bridge
                val err = startupFailure
                when {
                    err != null -> StartupErrorScreen(
                        err,
                        onRetry = {
                            startupFailure = null
                            coreReady = false
                            retry++
                        },
                        onStartFresh = {
                            // Recovery for an invalidated Keystore key: drop
                            // the now-unreadable wrapped key and the store it
                            // encrypted (the user confirmed this wipes the old
                            // conversations), then start over with a new key.
                            KeyVault(this@MainActivity).remove(CoreBridge.DEK_ID)
                            filesDir.resolve("ara").deleteRecursively()
                            startupFailure = null
                            coreReady = false
                            retry++
                        },
                    )
                    b == null -> {
                        // Same brand background as the native splash so there is
                        // no visible seam while the store finishes opening.
                        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                            Image(
                                painterResource(R.mipmap.ic_launcher_foreground),
                                contentDescription = null,
                                modifier = Modifier.size(96.dp),
                            )
                        }
                    }
                    else -> AraApp(
                        b,
                        prefillText,
                        prefillNonce = prefillNonce,
                        onPrefillConsumed = { prefillText = null },
                        crashReport = lastCrash,
                        themeMode = themeMode,
                        onThemeModeChange = {
                            themeMode = it
                            writeThemeModePref(this@MainActivity, it)
                        },
                        // Cycles ar -> en -> tr -> es; the label advertises the
                        // language it switches TO, named in that language itself.
                        languageLabel = run {
                            val order = listOf("ar", "en", "tr", "es")
                            val names = mapOf("ar" to "العربية", "en" to "English", "tr" to "Türkçe", "es" to "Español")
                            val i = order.indexOf(Locale.getDefault().language).let { if (it < 0) 0 else it }
                            names.getValue(order[(i + 1) % order.size])
                        },
                        onLanguageToggle = {
                            val order = listOf("ar", "en", "tr", "es")
                            val i = order.indexOf(Locale.getDefault().language).let { if (it < 0) 0 else it }
                            writeAppLocalePref(this@MainActivity, order[(i + 1) % order.size])
                            recreate()
                        },
                    )
                }
            }
        }
    }

    /** `singleTask` (manifest) routes a second launch here instead of
     *  starting a new instance — e.g. a second "Ask Ara" tap, or the
     *  launcher icon tapped while Ara is already open. Without this
     *  override that second launch would just bring the existing window
     *  forward with none of its own intent's data (a new selected text)
     *  ever read, since `onCreate` does not run again. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        processTextFrom(intent)?.let { prefillText = it; prefillNonce++ }
    }

    @Composable
    private fun StartupErrorScreen(failure: StartupFailure, onRetry: () -> Unit, onStartFresh: () -> Unit) {
        val ctx = LocalContext.current
        val scroll = rememberScrollState()
        var showTrace by remember { mutableStateOf(false) }
        var confirmFresh by remember { mutableStateOf(false) }
        // Code-review item 6a: human message first, technical trace
        // collapsible, and the action buttons pinned at the bottom so a long
        // trace can never push them off-screen.
        Column(
            Modifier.fillMaxSize().statusBarsPadding().padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                stringResource(if (failure.keyInvalidated) R.string.key_invalidated_title else R.string.startup_error_title),
                style = MaterialTheme.typography.titleMedium,
            )
            Text(
                stringResource(if (failure.keyInvalidated) R.string.key_invalidated_body else R.string.startup_error_human),
                style = MaterialTheme.typography.bodyMedium,
            )
            if (failure.keyInvalidated) {
                Button(onClick = { confirmFresh = true }) { Text(stringResource(R.string.start_fresh)) }
            }
            TextButton(onClick = { showTrace = !showTrace }) {
                Text(stringResource(R.string.startup_error_details))
            }
            if (showTrace) {
                // weight(1f, fill = false): the trace takes at most the space
                // left above the buttons; it scrolls and stays selectable
                // (a report the user cannot read/copy helps nobody).
                SelectionContainer(modifier = Modifier.weight(1f, fill = false).verticalScroll(scroll)) {
                    Text(failure.message, style = MaterialTheme.typography.bodySmall)
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = {
                    val clip = ctx.getSystemService(ClipboardManager::class.java)
                    clip?.setPrimaryClip(ClipData.newPlainText("Ara crash", failure.message))
                }) { Text(stringResource(R.string.copy)) }
                OutlinedButton(onClick = {
                    val send = Intent(Intent.ACTION_SEND).apply {
                        type = "text/plain"
                        putExtra(Intent.EXTRA_TEXT, failure.message)
                    }
                    ctx.startActivity(Intent.createChooser(send, null))
                }) { Text(stringResource(R.string.share)) }
                Button(onRetry) { Text(stringResource(R.string.startup_error_retry)) }
            }
        }
        if (confirmFresh) {
            AlertDialog(
                onDismissRequest = { confirmFresh = false },
                title = { Text(stringResource(R.string.start_fresh)) },
                text = { Text(stringResource(R.string.start_fresh_confirm)) },
                confirmButton = {
                    Button(onClick = { confirmFresh = false; onStartFresh() }) {
                        Text(stringResource(R.string.start_fresh))
                    }
                },
                dismissButton = {
                    TextButton(onClick = { confirmFresh = false }) { Text(stringResource(R.string.cancel)) }
                },
            )
        }
    }

    private fun processTextFrom(intent: Intent?): String? = intent
        ?.takeIf { it.action == Intent.ACTION_PROCESS_TEXT }
        ?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)
        ?.toString()
        ?.takeIf { it.isNotBlank() }

    /** Free the model's RAM when Android asks for memory. Runs off the main
     *  thread: this calls into the native engine, which must never block UI. */
    @Deprecated("Still delivered on all supported API levels")
    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) {
            lifecycleScope.launch(Dispatchers.IO) {
                runCatching { CoreBridge.get(this@MainActivity).core.unloadModel() }
            }
        }
    }
}

private val AraLight = lightColorScheme(
    // Matches the ARA web app: violet accent, white background, light-gray
    // flat cards, near-black headings, gray secondary text.
    primary = androidx.compose.ui.graphics.Color(0xFF7C3AED),
    onPrimary = androidx.compose.ui.graphics.Color.White,
    primaryContainer = androidx.compose.ui.graphics.Color(0xFFF3E8FF),
    onPrimaryContainer = androidx.compose.ui.graphics.Color(0xFF2E1065),
    secondary = androidx.compose.ui.graphics.Color(0xFF7C3AED),
    onSecondary = androidx.compose.ui.graphics.Color.White,
    secondaryContainer = androidx.compose.ui.graphics.Color(0xFFF3E8FF),
    onSecondaryContainer = androidx.compose.ui.graphics.Color(0xFF2E1065),
    tertiary = androidx.compose.ui.graphics.Color(0xFF7C3AED),
    tertiaryContainer = androidx.compose.ui.graphics.Color(0xFFF3E8FF),
    onTertiaryContainer = androidx.compose.ui.graphics.Color(0xFF2E1065),
    background = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    onBackground = androidx.compose.ui.graphics.Color(0xFF111827),
    surface = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    onSurface = androidx.compose.ui.graphics.Color(0xFF111827),
    surfaceVariant = androidx.compose.ui.graphics.Color(0xFFF4F4F6),
    onSurfaceVariant = androidx.compose.ui.graphics.Color(0xFF6B7280),
    surfaceTint = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainerLowest = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainerLow = androidx.compose.ui.graphics.Color(0xFFF9F9FB),
    surfaceContainer = androidx.compose.ui.graphics.Color(0xFFF4F4F6),
    surfaceContainerHigh = androidx.compose.ui.graphics.Color(0xFFEFEFF2),
    surfaceContainerHighest = androidx.compose.ui.graphics.Color(0xFFF3E8FF),
    outline = androidx.compose.ui.graphics.Color(0xFFD1D5DB),
    outlineVariant = androidx.compose.ui.graphics.Color(0xFFE5E7EB),
)

private val AraDark = darkColorScheme(
    primary = androidx.compose.ui.graphics.Color(0xFFA78BFA),
    onPrimary = androidx.compose.ui.graphics.Color(0xFF2E1065),
    primaryContainer = androidx.compose.ui.graphics.Color(0xFF2B2550),
    onPrimaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    secondary = androidx.compose.ui.graphics.Color(0xFFA78BFA),
    secondaryContainer = androidx.compose.ui.graphics.Color(0xFF2B2550),
    onSecondaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    tertiary = androidx.compose.ui.graphics.Color(0xFFA78BFA),
    tertiaryContainer = androidx.compose.ui.graphics.Color(0xFF2B2550),
    onTertiaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    background = androidx.compose.ui.graphics.Color(0xFF0E0D14),
    onBackground = androidx.compose.ui.graphics.Color(0xFFEDEBF5),
    surface = androidx.compose.ui.graphics.Color(0xFF17151F),
    onSurface = androidx.compose.ui.graphics.Color(0xFFEDEBF5),
    surfaceVariant = androidx.compose.ui.graphics.Color(0xFF211F2C),
    onSurfaceVariant = androidx.compose.ui.graphics.Color(0xFFA9A6BD),
    surfaceTint = androidx.compose.ui.graphics.Color(0xFF17151F),
    surfaceContainerLowest = androidx.compose.ui.graphics.Color(0xFF0E0D14),
    surfaceContainerLow = androidx.compose.ui.graphics.Color(0xFF17151F),
    surfaceContainer = androidx.compose.ui.graphics.Color(0xFF17151F),
    surfaceContainerHigh = androidx.compose.ui.graphics.Color(0xFF211F2C),
    surfaceContainerHighest = androidx.compose.ui.graphics.Color(0xFF2B2550),
    outline = androidx.compose.ui.graphics.Color(0xFF3A3750),
    outlineVariant = androidx.compose.ui.graphics.Color(0xFF2A2838),
)

private val AraShapes = androidx.compose.material3.Shapes(
    small = androidx.compose.foundation.shape.RoundedCornerShape(12.dp),
    medium = androidx.compose.foundation.shape.RoundedCornerShape(20.dp),
    large = androidx.compose.foundation.shape.RoundedCornerShape(20.dp),
    extraLarge = androidx.compose.foundation.shape.RoundedCornerShape(28.dp),
)

@Composable
fun AraTheme(mode: ThemeMode = ThemeMode.System, content: @Composable () -> Unit) {
    // Fixed brand palette: dynamic (wallpaper) color is intentionally off.
    val dark = when (mode) {
        ThemeMode.System -> isSystemInDarkTheme()
        ThemeMode.Light -> false
        ThemeMode.Dark -> true
    }
    MaterialTheme(colorScheme = if (dark) AraDark else AraLight, shapes = AraShapes, content = content)
}

/** Every destination in the app. Only [primary] entries show in the bottom
 *  bar — seven items there were unreadably cramped, so the three secondary
 *  screens live behind [More] (a real menu with labelled rows) instead. */
enum class Tab(val label: Int, val icon: Int) {
    Chat(R.string.tab_chat, R.drawable.ic_tab_chat),
    Files(R.string.tab_files, R.drawable.ic_tab_files),
    Models(R.string.tab_models, R.drawable.ic_tab_models),
    Missions(R.string.tab_missions, R.drawable.ic_tab_missions),
    More(R.string.tab_more, R.drawable.ic_tab_more),
    Skills(R.string.tab_skills, R.drawable.ic_tab_skills),
    Security(R.string.tab_security, R.drawable.ic_tab_security),
    Settings(R.string.tab_settings, R.drawable.ic_tab_settings),
    Store(R.string.tab_store, R.drawable.ic_tab_store);

    companion object {
        /** Bottom-bar destinations, in display order. */
        val primary = listOf(Chat, Files, Models, Missions, More)
        /** Destinations reachable from the More menu. */
        val secondary = listOf(Store, Skills, Security, Settings)
    }
}

@Composable
private fun AraApp(
    bridge: CoreBridge,
    prefillText: String? = null,
    prefillNonce: Int = 0,
    onPrefillConsumed: () -> Unit = {},
    crashReport: String? = null,
    themeMode: ThemeMode = ThemeMode.System,
    onThemeModeChange: (ThemeMode) -> Unit = {},
    languageLabel: String = "العربية",
    onLanguageToggle: () -> Unit = {},
) {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    val ctx = LocalContext.current
    var reduceMotionPref by remember { mutableStateOf(readReduceMotionPref(ctx)) }
    var speakRepliesPref by remember { mutableStateOf(readSpeakRepliesPref(ctx)) }
    var enterSendsPref by remember { mutableStateOf(readEnterSendsPref(ctx)) }
    val reduceMotion = reduceMotionPref || systemRemovesAnimations()
    val tabTransitionMillis = if (reduceMotion) 0 else 150

    // Resume missions left running across an app close/reboot. Best-effort:
    // a mission that doesn't resume yet is still safe — nothing executes
    // without the confirmation it was already waiting on. The notification
    // permission is deliberately NOT requested here: it is asked at the
    // moment the user creates their first mission (code-review item 5).
    LaunchedEffect(Unit) {
        runCatching { bridge.io { resumableMissions() } }.getOrNull()?.forEach { id ->
            MissionWorker.enqueueNext(ctx, id)
        }
        runCatching { SchedulerWorker.ensureScheduled(ctx) }
    }

    CompositionLocalProvider(LocalReduceMotion provides reduceMotion) {
        // Back (code-review item 2): a secondary screen returns to More, any
        // other tab returns to Chat, and on Chat the gesture keeps its
        // default behavior (leaves the app) - the handler is disabled there.
        val currentTab = Tab.entries[tab]
        androidx.activity.compose.BackHandler(enabled = currentTab != Tab.Chat) {
            tab = if (currentTab in Tab.secondary) Tab.More.ordinal else Tab.Chat.ordinal
        }
        var showHistory by remember { mutableStateOf(false) }
        var showModelSheet by remember { mutableStateOf(false) }
        Scaffold(
            topBar = {
                val session = ChatSession.get(ctx)
                val loaded = session.loaded
                AraTopBar(
                    statusLabel = loaded?.removePrefix("cloud:") ?: stringResource(R.string.no_model_loaded),
                    statusIsCloud = loaded?.startsWith("cloud:") == true,
                    onStatusClick = { showModelSheet = true },
                    onHistory = { showHistory = true },
                    onSettings = { tab = Tab.Settings.ordinal },
                )
            },
            bottomBar = {
                NavigationBar {
                    val current = Tab.entries[tab]
                    Tab.primary.forEach { t ->
                        NavigationBarItem(
                            // More stays highlighted while one of its child
                            // screens is open, so the bar never shows "nothing
                            // selected" on a secondary screen.
                            selected = current == t || (t == Tab.More && current in Tab.secondary),
                            onClick = { tab = t.ordinal },
                            icon = { Icon(painterResource(t.icon), contentDescription = null) },
                            label = { Text(stringResource(t.label)) },
                        )
                    }
                }
            },
        ) { pad ->
            // Item 11 (VERIFY, confirmed): padding(pad) alone does not
            // CONSUME the insets, so a child's imePadding() added the full
            // keyboard height on top of the bottom bar's padding - a gap
            // the height of the bar above the keyboard. Consuming the
            // insets here makes imePadding subtract what was already paid.
            Box(Modifier.fillMaxSize().padding(pad).consumeWindowInsets(pad)) {
                Column(Modifier.fillMaxSize()) {
                // A crash from the PREVIOUS session is a dismissible banner
                // (code-review item 6c), never a screen that blocks the app.
                var crashBanner by remember { mutableStateOf(crashReport) }
                crashBanner?.let { report ->
                    fun dismissCrash() {
                        CrashReporter.clear(ctx)
                        crashBanner = null
                    }
                    Card(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp)) {
                        Column(Modifier.padding(horizontal = 14.dp, vertical = 6.dp)) {
                            Text(
                                stringResource(R.string.crash_banner_title),
                                style = MaterialTheme.typography.titleSmall,
                                color = MaterialTheme.colorScheme.error,
                            )
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                TextButton(onClick = {
                                    val clip = ctx.getSystemService(ClipboardManager::class.java)
                                    clip?.setPrimaryClip(ClipData.newPlainText("Ara crash", report))
                                    dismissCrash()
                                }) { Text(stringResource(R.string.copy)) }
                                TextButton(onClick = ::dismissCrash) { Text(stringResource(R.string.crash_banner_dismiss)) }
                            }
                        }
                    }
                }
                AnimatedContent(
                    targetState = tab,
                    modifier = Modifier.weight(1f),
                    transitionSpec = {
                        fadeIn(tween(tabTransitionMillis)) togetherWith fadeOut(tween(tabTransitionMillis))
                    },
                    label = "tab",
                ) { i ->
                    when (Tab.entries[i]) {
                        Tab.Chat -> ChatScreen(
                            bridge,
                            onNeedModel = { tab = Tab.Models.ordinal },
                            prefillText = prefillText,
                            prefillNonce = prefillNonce,
                            onPrefillConsumed = onPrefillConsumed,
                            speakReplies = speakRepliesPref,
                            enterSends = enterSendsPref,
                        )
                        Tab.Files -> FilesScreen(bridge)
                        Tab.Models -> ModelsScreen(bridge)
                        Tab.Missions -> MissionsScreen(bridge)
                        Tab.More -> MoreScreen(onOpen = { tab = it.ordinal })
                        Tab.Skills -> SkillsScreen(bridge)
                        Tab.Security -> SecurityScreen(bridge)
                        Tab.Store -> StoreScreen(bridge)
                        Tab.Settings -> SettingsScreen(
                            bridge,
                            reduceMotion = reduceMotionPref,
                            onReduceMotionChange = { reduceMotionPref = it; writeReduceMotionPref(ctx, it) },
                            speakReplies = speakRepliesPref,
                            onSpeakRepliesChange = { speakRepliesPref = it; writeSpeakRepliesPref(ctx, it) },
                            enterSends = enterSendsPref,
                            onEnterSendsChange = { enterSendsPref = it; writeEnterSendsPref(ctx, it) },
                            themeMode = themeMode,
                            onThemeModeChange = onThemeModeChange,
                            languageLabel = languageLabel,
                            onLanguageToggle = onLanguageToggle,
                        )
                    }
                }
                }
            }
        }
        // Controls 2: history and the model switcher open from the top bar.
        if (showHistory) {
            HistorySheet(
                bridge,
                onDismiss = { showHistory = false },
                onOpen = { id ->
                    showHistory = false
                    tab = Tab.Chat.ordinal
                    ChatSession.get(ctx).openConversation(bridge, id)
                },
            )
        }
        if (showModelSheet) {
            ModelStatusSheet(
                bridge,
                onDismiss = { showModelSheet = false },
                onMoreModels = {
                    showModelSheet = false
                    tab = Tab.Models.ordinal
                },
            )
        }
    }
}

/** The violet rounded-square "A" from the ARA web app header. */
@Composable
private fun BrandMark() {
    Box(
        Modifier
            .size(30.dp)
            .background(MaterialTheme.colorScheme.primary, RoundedCornerShape(9.dp)),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            "A",
            color = MaterialTheme.colorScheme.onPrimary,
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.Bold,
        )
    }
}

/** Top bar (controls spec 2): brand on one side; on the other the
 *  high-frequency controls - a tappable model-status chip (model name +
 *  local/cloud icon, opens the model sheet), a history icon and a
 *  settings gear. Language and theme moved to Settings: they are
 *  once-in-a-while controls and no longer occupy the top bar. Navigation
 *  itself stays in the bottom bar (user decision 2026-11-28: no side
 *  drawer). */
@Composable
private fun AraTopBar(
    statusLabel: String,
    statusIsCloud: Boolean,
    onStatusClick: () -> Unit,
    onHistory: () -> Unit,
    onSettings: () -> Unit,
) {
    Column {
        Row(
            Modifier
                .fillMaxWidth()
                .background(MaterialTheme.colorScheme.background)
                // The app draws edge-to-edge; without this the clock and
                // status icons render ON TOP of the bar (user screenshots,
                // 2026-11-28).
                .statusBarsPadding()
                .padding(horizontal = 12.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BrandMark()
            Spacer(Modifier.width(8.dp))
            Text(
                stringResource(R.string.brand_name),
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onBackground,
            )
            Spacer(Modifier.weight(1f))
            Row(
                Modifier
                    .clip(RoundedCornerShape(50))
                    .background(MaterialTheme.colorScheme.surfaceVariant)
                    .clickable(onClick = onStatusClick)
                    .padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    painterResource(if (statusIsCloud) R.drawable.ic_cloud else R.drawable.ic_smartphone),
                    contentDescription = null,
                    modifier = Modifier.size(16.dp),
                    tint = if (statusIsCloud) MaterialTheme.colorScheme.tertiary
                        else MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.width(6.dp))
                Text(
                    statusLabel,
                    style = MaterialTheme.typography.labelMedium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.widthIn(max = 140.dp),
                )
            }
            IconButton(onClick = onHistory) {
                Icon(
                    painterResource(R.drawable.ic_history),
                    contentDescription = stringResource(R.string.history),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            IconButton(onClick = onSettings) {
                Icon(
                    painterResource(R.drawable.ic_settings),
                    contentDescription = stringResource(R.string.tab_settings),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
    }
}
