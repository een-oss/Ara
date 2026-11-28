package ai.ara.app

import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.clickable
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.util.TimeZone

/** Raw manifest URL (public repo, https). Refreshed on screen open. */
private const val MANIFEST_URL = "https://raw.githubusercontent.com/een-oss/Ara/main/addons/manifest.json"

/**
 * The add-on store (docs/ADDON_STORE_DESIGN.md): catalog from the repo
 * manifest, regional pricing from the device locale + timezone (never
 * GPS), manual payment (wallets primary, Binance Pay second), and license
 * activation by pasting the device-bound code. Anti-tamper: activation is
 * refused when [Integrity.paidAddonsAllowed] fails (debugger attached or
 * a repackaged app once the release cert is stamped).
 *
 * Activated add-ons install their sealed pack file here (picked from
 * storage, opened only with the license code as key material). What is
 * deliberately NOT here yet: the owner's payment handles, which ship in
 * the manifest payment block once he publishes them - until then the buy
 * sheet says to ask the Telegram bot.
 */
@Composable
fun StoreScreen(bridge: CoreBridge) {
    val ctx = LocalContext.current
    val vault = remember { KeyVault(ctx) }
    val scope = rememberCoroutineScope()
    // A1: typed, validated catalog entries - raw remote JSON is never
    // read inside composition.
    var catalog by remember { mutableStateOf(emptyList<Addon>()) }
    var catalogSkipped by remember { mutableIntStateOf(0) }
    var strictOffline by remember { mutableStateOf(false) }
    var activated by remember { mutableStateOf(emptyList<JSONObject>()) }
    var deviceId by remember { mutableStateOf("") }
    var allowed by remember { mutableStateOf(true) }
    var buying by remember { mutableStateOf<Addon?>(null) }
    var code by remember { mutableStateOf("") }
    var status by remember { mutableStateOf<String?>(null) }
    var buyError by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    var reload by remember { mutableIntStateOf(0) }
    // Pack installation: activated add-ons install their sealed pack file
    // (sent by the owner with the license code). The code that activated
    // the add-on is the pack's key material; it lives in the vault.
    var packsInstalled by remember { mutableStateOf(emptySet<String>()) }
    var installingId by remember { mutableStateOf<String?>(null) }
    val packLauncher = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.GetContent(),
    ) { uri ->
        val id = installingId
        installingId = null
        if (uri == null || id == null) return@rememberLauncherForActivityResult
        scope.launch {
            busy = true
            status = try {
                val bytes = ctx.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: error("تعذّر قراءة الملف")
                val storedCode = vault.get("license_$id")
                    ?: error("رمز التفعيل غير موجود على هذا الجهاز")
                bridge.io { installAddonPack(id, storedCode, bytes) }
                reload++
                null
            } catch (e: Exception) {
                e.rethrowIfCancellation().message
            }
            busy = false
        }
    }
    val arabic = isArabicLocale()

    // Device fit: show only add-ons this device can actually run (RAM + free
    // storage; CPU/device-class fields reserved in the manifest for later).
    val ramGiB = remember {
        val mi = android.app.ActivityManager.MemoryInfo()
        ctx.getSystemService(android.app.ActivityManager::class.java).getMemoryInfo(mi)
        mi.totalMem.toDouble() / (1024.0 * 1024.0 * 1024.0)
    }
    // A7: recompute free storage on every reload (the user may have freed
    // space), and tolerate totalMem under-reporting (a "4 GB" phone
    // reports ~3.7 GiB).
    var freeMb by remember { mutableStateOf(0L) }
    var query by remember { mutableStateOf("") }
    LaunchedEffect(reload) {
        freeMb = android.os.StatFs(ctx.filesDir.absolutePath).availableBytes / (1024 * 1024)
    }
    fun fits(a: Addon) = ramGiB >= a.minRamGb * 0.9 && freeMb >= a.minFreeMb
    val shown = catalog.filter { fits(it) }
        .filter {
            query.isBlank() || it.nameEn.contains(query, true) || it.nameAr.contains(query, true) ||
                it.descEn.contains(query, true) || it.descAr.contains(query, true)
        }
        .sortedBy { it.order }
    val hidden = catalog.filter { !fits(it) }.sortedBy { it.order }

    LaunchedEffect(reload) {
        status = try {
            deviceId = bridge.io { deviceId() }
            allowed = Integrity.paidAddonsAllowed(ctx, bridge.io { debuggerAttached() })
            // Refresh over https; fall back to the last cached catalog, then
            // to the copy bundled in the APK (assets/addons_manifest.json,
            // copied from addons/manifest.json at build time). The bundled
            // copy is what a fresh install shows with no network, and what
            // any install shows while a refresh fails - the store must never
            // look empty on a working phone (user report 2026-11-28).
            strictOffline = bridge.io { strictOffline() }
            try {
                // A4: strict offline never fetches - cached/bundled only.
                if (strictOffline) error("strict offline")
                bridge.io { refreshAddons(MANIFEST_URL) }
            } catch (_: Exception) {
                val cached = bridge.io { addonsCatalog() }
                if (runCatching { JSONArray(cached).length() }.getOrDefault(0) > 0) {
                    cached
                } else {
                    bridge.io {
                        ctx.assets.open("addons_manifest.json").bufferedReader()
                            .use { it.readText() }
                    }.let { JSONObject(it).getJSONArray("addons").toString() }
                }
            }.let {
                val parsed = AddonParser.parseAddons(it)
                catalog = parsed.addons
                catalogSkipped = parsed.skipped
            }
            activated = JSONArray(bridge.io { activatedAddons() }).objects()
            packsInstalled = activated.mapNotNull { a ->
                val aid = a.getString("addon_id")
                if (bridge.io { addonPackInstalled(aid) }) aid else null
            }.toSet()
            null
        } catch (e: Exception) {
            e.rethrowIfCancellation().message
        }
    }

    // Theme spec D17: cap content width on tablets/foldables.
    LazyColumn(
        Modifier.fillMaxWidth().widthIn(max = 640.dp).padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Text(
                stringResource(R.string.store_title),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(top = 16.dp, bottom = 2.dp),
            )
            Text(stringResource(R.string.store_note), style = MaterialTheme.typography.bodySmall)
        }
        if (catalog.size > 8) {
            // B12: search + category chips only once the catalog is big
            // enough to need them.
            item {
                OutlinedTextField(
                    query, { query = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.search)) },
                    singleLine = true,
                )
            }
        }
        if (activated.isNotEmpty()) {
            // B11: everything the buyer owns, with dates, expiry, renew,
            // and pack state - before the catalog, not buried in it.
            item {
                Card(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(stringResource(R.string.store_my_addons),
                            style = MaterialTheme.typography.titleMedium)
                        activated.forEach { lic ->
                            val aid = lic.getString("addon_id")
                            val entry = catalog.firstOrNull { it.id == aid }
                            val name = entry?.name(arabic) ?: aid
                            val issued = java.text.DateFormat.getDateInstance()
                                .format(java.util.Date(lic.getLong("issued_unix") * 1000))
                            val exp = if (lic.isNull("expires_unix")) null else lic.getLong("expires_unix")
                            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(name, style = MaterialTheme.typography.bodyMedium)
                                Text(
                                    if (exp == null) {
                                        stringResource(R.string.store_activated_on, issued)
                                    } else {
                                        val daysLeft = ((exp - System.currentTimeMillis() / 1000) / 86400)
                                            .coerceAtLeast(0)
                                        stringResource(R.string.store_expires_in, daysLeft)
                                    },
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    if (packsInstalled.contains(aid)) {
                                        Text(stringResource(R.string.store_pack_installed),
                                            color = LocalAraColors.current.success,
                                            style = MaterialTheme.typography.bodySmall)
                                    } else {
                                        TextButton(
                                            enabled = allowed && !busy,
                                            onClick = { installingId = aid; packLauncher.launch("*/*") },
                                        ) { Text(stringResource(R.string.store_install_pack)) }
                                    }
                                    if (exp != null && entry != null) {
                                        // Renew: same buy sheet; the half-price
                                        // rule is the owner's side of the flow.
                                        TextButton(
                                            enabled = allowed && !busy && !strictOffline,
                                            onClick = { buying = entry; code = "" },
                                        ) { Text(stringResource(R.string.store_renew)) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if (strictOffline) {
            item {
                Card(Modifier.fillMaxWidth()) {
                    Text(
                        stringResource(R.string.store_offline_note),
                        Modifier.padding(14.dp),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
        if (!allowed) {
            // A8: neutral wording + Retry; the accusation is gone, the
            // enforcement stays inside the core's license verification.
            item {
                Card(Modifier.fillMaxWidth()) {
                    Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            stringResource(R.string.store_tamper_block),
                            Modifier.weight(1f),
                            style = MaterialTheme.typography.bodySmall,
                        )
                        TextButton(onClick = { reload++ }) { Text(stringResource(R.string.retry)) }
                    }
                }
            }
        }
        items(shown, key = { it.id }) { a ->
            val id = a.id
            val isActivated = activated.any { it.getString("addon_id") == id }
            val comingSoon = !a.available
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        // A6: icons come from a bundled, code-mapped set.
                        androidx.compose.material3.Icon(
                            painterResource(addonIconRes(a.icon)),
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.size(28.dp),
                        )
                        Spacer(Modifier.width(10.dp))
                        Text(a.name(arabic), style = MaterialTheme.typography.titleMedium)
                    }
                    Text(a.desc(arabic), style = MaterialTheme.typography.bodySmall)
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(
                                regionalPrice(ctx, a),
                                style = MaterialTheme.typography.titleSmall,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            Text(
                                stringResource(R.string.store_price_tier_note),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        when {
                            isActivated && packsInstalled.contains(id) ->
                                Text(stringResource(R.string.store_pack_installed), color = MaterialTheme.colorScheme.primary)
                            isActivated ->
                                Button(
                                    enabled = allowed && !busy,
                                    onClick = { installingId = id; packLauncher.launch("*/*") },
                                ) { Text(stringResource(R.string.store_install_pack)) }
                            comingSoon -> Text(stringResource(R.string.store_coming_soon), style = MaterialTheme.typography.bodySmall)
                            else -> Button(
                                enabled = allowed && !busy && !strictOffline,
                                onClick = { buying = a; code = "" },
                            ) { Text(stringResource(R.string.store_buy)) }
                        }
                    }
                    a.durationDays?.let {
                        Text(
                            stringResource(R.string.store_duration_year),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }
        }
        if (hidden.isNotEmpty()) {
            item {
                var showHidden by remember { mutableStateOf(false) }
                Text(
                    stringResource(R.string.store_hidden_section, hidden.size),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { showHidden = !showHidden }
                        .padding(vertical = 8.dp),
                )
                if (showHidden) {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        hidden.forEach { a ->
                            val reason = if (ramGiB < a.minRamGb * 0.9)
                                stringResource(R.string.store_reason_ram, a.minRamGb)
                            else stringResource(R.string.store_reason_storage, a.minFreeMb)
                            Text(
                                "${a.name(arabic)} - $reason",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }
        }
        if (catalog.isEmpty() && status == null) {
            item {
                Text(
                    stringResource(R.string.store_empty),
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(top = 8.dp),
                )
            }
        }
        item {
            AnimatedVisibility(status != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
                Text(status.orEmpty(), color = MaterialTheme.colorScheme.error, modifier = Modifier.liveRegionAnnounce())
            }
            Text("", Modifier.padding(bottom = 24.dp))
        }
    }

    buying?.let { a ->
        val id = a.id
        // B10: the buy flow is a scrollable bottom sheet (keyboard-safe),
        // with everything the buyer needs in one place; B9: errors and
        // progress live INSIDE the sheet, never in the list behind it.
        androidx.compose.material3.ModalBottomSheet(onDismissRequest = { buying = null }) {
            Column(
                Modifier.fillMaxWidth()
                    .verticalScroll(androidx.compose.foundation.rememberScrollState())
                    .imePadding()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 24.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text(stringResource(R.string.store_buy_title, a.name(arabic)),
                    style = MaterialTheme.typography.titleMedium)
                Text(stringResource(R.string.store_buy_steps, regionalPrice(ctx, a)),
                    style = MaterialTheme.typography.bodySmall)

                // Payment methods by region (B10): Egypt wallets for Egypt,
                // Binance Pay otherwise. Handles ship in the signed manifest
                // later (A2); until then a clear contact state, not a dead end.
                Text(stringResource(R.string.store_payment_methods), style = MaterialTheme.typography.titleSmall)
                Text(
                    stringResource(
                        if (isEgyptRegion()) R.string.store_payment_eg else R.string.store_payment_intl,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                )

                Text(stringResource(R.string.store_your_device_id), style = MaterialTheme.typography.titleSmall)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    SelectionContainer(Modifier.weight(1f)) {
                        Text(deviceId, fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodySmall)
                    }
                    TextButton(onClick = {
                        ctx.getSystemService(android.content.ClipboardManager::class.java)
                            ?.setPrimaryClip(android.content.ClipData.newPlainText("Ara device id", deviceId))
                    }) { Text(stringResource(R.string.copy)) }
                    TextButton(onClick = {
                        val intent = android.content.Intent(android.content.Intent.ACTION_SEND)
                            .setType("text/plain")
                            .putExtra(android.content.Intent.EXTRA_TEXT, deviceId)
                        ctx.startActivity(android.content.Intent.createChooser(intent, null))
                    }) { Text(stringResource(R.string.share)) }
                }

                // Order via Telegram: payload <= 64 chars, [A-Za-z0-9_-] -
                // addon id + short hash of the device id (B10).
                TextButton(onClick = {
                    val payload = orderPayload(id, deviceId)
                    runCatching {
                        ctx.startActivity(
                            android.content.Intent(
                                android.content.Intent.ACTION_VIEW,
                                android.net.Uri.parse("https://t.me/AraStoreBot?start=$payload"),
                            ),
                        )
                    }
                }) { Text(stringResource(R.string.store_order_telegram)) }

                var showCode by remember { mutableStateOf(false) }
                OutlinedTextField(
                    code, { code = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.store_code_label)) },
                    singleLine = true,
                    visualTransformation = if (showCode) androidx.compose.ui.text.input.VisualTransformation.None
                        else PasswordVisualTransformation(),
                    trailingIcon = {
                        TextButton(onClick = { showCode = !showCode }) {
                            Text(stringResource(if (showCode) R.string.hide else R.string.show))
                        }
                    },
                )
                TextButton(onClick = {
                    val clip = ctx.getSystemService(android.content.ClipboardManager::class.java)
                        ?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.text?.toString()
                    if (!clip.isNullOrBlank()) code = clip.trim()
                }) { Text(stringResource(R.string.paste_from_clipboard)) }

                // B9: the inline error lives here, inside the sheet.
                buyError?.let {
                    Text(it, color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(enabled = !busy && code.isNotBlank(), onClick = {
                        scope.launch {
                            busy = true
                            buyError = null
                            try {
                                bridge.io { activateAddon(id, code.trim()) }
                                // The code is pack key material: vault,
                                // never the core's files.
                                vault.put("license_$id", code.trim())
                                buying = null
                                // B9: success feedback says what happens next.
                                status = ctx.getString(R.string.store_activated_next)
                                reload++
                            } catch (e: Exception) {
                                buyError = e.rethrowIfCancellation().message
                            }
                            busy = false
                        }
                    }) {
                        if (busy) {
                            androidx.compose.material3.CircularProgressIndicator(
                                Modifier.size(16.dp), strokeWidth = 2.dp)
                            Spacer(Modifier.width(8.dp))
                        }
                        Text(stringResource(R.string.store_activate))
                    }
                    TextButton(onClick = { buying = null }) { Text(stringResource(R.string.cancel)) }
                }
            }
        }
    }
}

/** B10: Telegram order payload - addon id + 8-char FNV hash of the device
 *  id, restricted to [A-Za-z0-9_-], always <= 64 chars. Pure + tested. */
fun orderPayload(addonId: String, deviceId: String): String {
    var h = 1469598103934665603L
    for (b in deviceId.toByteArray()) {
        h = h xor (b.toLong() and 0xff)
        h = h * 1099511628211L
    }
    val hash = java.lang.Long.toHexString(h).takeLast(8)
    val clean = { t: String -> t.replace(Regex("[^A-Za-z0-9_-]"), "_") }
    return (clean(addonId) + "_" + hash).take(64)
}

/**
 * Regional price for one catalog entry: Egypt tier from the device region,
 * else a USD tier by country/timezone group. Owner-editable per add-on in
 * the manifest. Unknown region falls back to the high (US) tier.
 */
fun isEgyptRegion(): Boolean {
    val region = java.util.Locale.getDefault().country.uppercase()
    val tz = TimeZone.getDefault().id
    return region == "EG" || tz == "Africa/Cairo"
}

private fun regionalPrice(ctx: android.content.Context, a: Addon): String {
    // B13: locale-aware currency text with bidi isolation, so "$4.99" and
    // "50 جنيه" never break RTL lines.
    val bidi = android.text.BidiFormatter.getInstance()
    val region = java.util.Locale.getDefault().country.uppercase()
    return when {
        isEgyptRegion() -> bidi.unicodeWrap("${a.priceEgpEg} ${ctx.getString(R.string.egp)}")
        region in HIGH_INCOME -> bidi.unicodeWrap("$" + a.priceUsdHigh)
        region in MID_INCOME -> bidi.unicodeWrap("$" + a.priceUsdMid)
        region.isNotEmpty() -> bidi.unicodeWrap("$" + a.priceUsdLow)
        else -> bidi.unicodeWrap("$" + a.priceUsdHigh)
    }
}

private val HIGH_INCOME = setOf(
    "US", "CA", "GB", "IE", "FR", "DE", "NL", "BE", "LU", "CH", "AT", "IT",
    "ES", "PT", "SE", "NO", "DK", "FI", "IS", "JP", "KR", "AU", "NZ", "SG",
    "IL", "TW", "HK",
)
private val MID_INCOME = setOf(
    "SA", "AE", "KW", "QA", "BH", "OM", "PL", "CZ", "SK", "HU", "RO", "BG",
    "HR", "GR", "TR", "RU", "BR", "MX", "AR", "CL", "CO", "PE", "CN", "MY",
    "TH", "ZA",
)
