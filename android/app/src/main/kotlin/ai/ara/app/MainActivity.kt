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
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.OutlinedButton
import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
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
import androidx.compose.ui.unit.dp
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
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
        val lastCrash = CrashReporter.read(this)
        setContent {
            var themeMode by remember { mutableStateOf(readThemeModePref(this@MainActivity)) }
            AraTheme(themeMode) {
                var bridge by remember { mutableStateOf<CoreBridge?>(null) }
                var startupError by remember { mutableStateOf<String?>(lastCrash) }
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
                        bridge = CoreBridge.getAsync(this@MainActivity)
                    } catch (t: Throwable) {
                        startupError = "${t::class.java.simpleName}: ${t.message ?: "unknown startup error"}"
                    } finally {
                        coreReady = true
                    }
                }
                val b = bridge
                val err = startupError
                when {
                    err != null -> StartupErrorScreen(err) {
                        CrashReporter.clear(this@MainActivity)
                        startupError = null
                        coreReady = false
                        retry++
                    }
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
                        themeMode = themeMode,
                        onThemeModeChange = {
                            themeMode = it
                            writeThemeModePref(this@MainActivity, it)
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
        processTextFrom(intent)?.let { prefillText = it }
    }

    @Composable
    private fun StartupErrorScreen(error: String, onRetry: () -> Unit) {
        val ctx = LocalContext.current
        val scroll = rememberScrollState()
        Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(stringResource(R.string.startup_error_title), style = MaterialTheme.typography.titleMedium)
                // Error body is scrollable + selectable so the user can copy
                // a stack trace to send us — a crash report they cannot read
                // is worth nothing to either side.
                SelectionContainer(modifier = Modifier.verticalScroll(scroll)) {
                    Text(error, style = MaterialTheme.typography.bodySmall)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = {
                        val clip = ctx.getSystemService(ClipboardManager::class.java)
                        clip?.setPrimaryClip(ClipData.newPlainText("Ara crash", error))
                    }) { Text(stringResource(R.string.copy)) }
                    Button(onRetry) { Text(stringResource(R.string.startup_error_retry)) }
                }
            }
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
    primary = androidx.compose.ui.graphics.Color(0xFF6D4AFF),
    onPrimary = androidx.compose.ui.graphics.Color.White,
    primaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    onPrimaryContainer = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    secondary = androidx.compose.ui.graphics.Color(0xFF6D4AFF),
    onSecondary = androidx.compose.ui.graphics.Color.White,
    secondaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    onSecondaryContainer = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    tertiary = androidx.compose.ui.graphics.Color(0xFF6D4AFF),
    tertiaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    onTertiaryContainer = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    background = androidx.compose.ui.graphics.Color(0xFFF7F5F2),
    onBackground = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    surface = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    onSurface = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    surfaceVariant = androidx.compose.ui.graphics.Color(0xFFF1EEF9),
    onSurfaceVariant = androidx.compose.ui.graphics.Color(0xFF6B6880),
    surfaceTint = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainerLowest = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainerLow = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainer = androidx.compose.ui.graphics.Color(0xFFFFFFFF),
    surfaceContainerHigh = androidx.compose.ui.graphics.Color(0xFFF7F5F2),
    surfaceContainerHighest = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    outline = androidx.compose.ui.graphics.Color(0xFFD9D4CC),
    outlineVariant = androidx.compose.ui.graphics.Color(0xFFECE8E2),
)

private val AraDark = darkColorScheme(
    primary = androidx.compose.ui.graphics.Color(0xFFB4A2FF),
    onPrimary = androidx.compose.ui.graphics.Color(0xFF1F1B3A),
    primaryContainer = androidx.compose.ui.graphics.Color(0xFF2B2550),
    onPrimaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    secondary = androidx.compose.ui.graphics.Color(0xFFB4A2FF),
    secondaryContainer = androidx.compose.ui.graphics.Color(0xFF2B2550),
    onSecondaryContainer = androidx.compose.ui.graphics.Color(0xFFEDE9FE),
    tertiary = androidx.compose.ui.graphics.Color(0xFFB4A2FF),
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
    Settings(R.string.tab_settings, R.drawable.ic_tab_settings);

    companion object {
        /** Bottom-bar destinations, in display order. */
        val primary = listOf(Chat, Files, Models, Missions, More)
        /** Destinations reachable from the More menu. */
        val secondary = listOf(Skills, Security, Settings)
    }
}

@Composable
private fun AraApp(
    bridge: CoreBridge,
    prefillText: String? = null,
    themeMode: ThemeMode = ThemeMode.System,
    onThemeModeChange: (ThemeMode) -> Unit = {},
) {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    val ctx = LocalContext.current
    val notifLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    var reduceMotionPref by remember { mutableStateOf(readReduceMotionPref(ctx)) }
    var speakRepliesPref by remember { mutableStateOf(readSpeakRepliesPref(ctx)) }
    val reduceMotion = reduceMotionPref || systemRemovesAnimations()
    val tabTransitionMillis = if (reduceMotion) 0 else 150

    // Resume missions left running across an app close/reboot, and ask
    // (once) for the permission that lets their notifications show. Both
    // are best-effort: a mission that doesn't resume yet is still safe —
    // nothing executes without the confirmation it was already waiting on.
    LaunchedEffect(Unit) {
        runCatching { bridge.io { resumableMissions() } }.getOrNull()?.forEach { id ->
            MissionWorker.enqueueNext(ctx, id)
        }
        runCatching { SchedulerWorker.ensureScheduled(ctx) }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ctx.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            notifLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }

    CompositionLocalProvider(LocalReduceMotion provides reduceMotion) {
        Scaffold(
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
            Box(Modifier.fillMaxSize().padding(pad)) {
                AnimatedContent(
                    targetState = tab,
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
                            speakReplies = speakRepliesPref,
                        )
                        Tab.Files -> FilesScreen(bridge)
                        Tab.Models -> ModelsScreen(bridge)
                        Tab.Missions -> MissionsScreen(bridge)
                        Tab.More -> MoreScreen(onOpen = { tab = it.ordinal })
                        Tab.Skills -> SkillsScreen(bridge)
                        Tab.Security -> SecurityScreen(bridge)
                        Tab.Settings -> SettingsScreen(
                            bridge,
                            reduceMotion = reduceMotionPref,
                            onReduceMotionChange = { reduceMotionPref = it; writeReduceMotionPref(ctx, it) },
                            speakReplies = speakRepliesPref,
                            onSpeakRepliesChange = { speakRepliesPref = it; writeSpeakRepliesPref(ctx, it) },
                            themeMode = themeMode,
                            onThemeModeChange = onThemeModeChange,
                        )
                    }
                }
            }
        }
    }
}
