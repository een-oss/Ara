@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package ai.ara.app

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

/**
 * API Hub in Settings (user decision 2026-11-28, see
 * docs/ACCOUNT_LINKING_DESIGN.md): cloud providers with the user's own key,
 * selectable as the active model. The 2026-11-27 local-only UI decision
 * kept this out of ModelsScreen; the user has now explicitly asked for it,
 * managed from Settings where the other credentials live.
 *
 * Security shape (unchanged from the FFI contract): the key lives only in
 * [KeyVault] (Android Keystore), `providers.json` stores metadata without
 * it, sending requires an explicit per-provider consent that the consent
 * dialog records through `setCloudConsent`, the privacy shield defaults
 * on, and the whole section is hidden under Strict offline — the core
 * refuses every cloud call there before any socket opens.
 */
@Composable
fun ApiHubSection(bridge: CoreBridge, strictOffline: Boolean) {
    if (strictOffline) return
    val ctx = LocalContext.current
    val vault = remember { KeyVault(ctx) }
    val scope = rememberCoroutineScope()
    var presets by remember { mutableStateOf(emptyList<JSONObject>()) }
    var providers by remember { mutableStateOf(emptyList<JSONObject>()) }
    var adding by remember { mutableStateOf<JSONObject?>(null) } // preset being added
    var model by remember { mutableStateOf("") }
    var editing by remember { mutableStateOf(false) }
    var modelChoices by remember { mutableStateOf(emptyList<String>()) }
    var activeModel by remember { mutableStateOf<String?>(null) }
    var key by remember { mutableStateOf("") }
    var shield by remember { mutableStateOf(true) }
    var status by remember { mutableStateOf<String?>(null) }
    var ok by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    var consentFor by remember { mutableStateOf<JSONObject?>(null) }
    var confirmDelete by remember { mutableStateOf<JSONObject?>(null) }
    var reload by remember { mutableIntStateOf(0) }
    var tokenSaving by remember { mutableStateOf(false) }
    var autoRouter by remember { mutableStateOf(false) }
    var routerModel by remember { mutableStateOf<String?>(null) }
    var usage by remember { mutableStateOf<JSONObject?>(null) }
    val connectionOkTemplate = stringResource(R.string.connection_ok)
    val runningCloudTemplate = stringResource(R.string.running_cloud)

    LaunchedEffect(Unit) {
        status = try {
            presets = JSONArray(bridge.io { cloudPresets() }).objects()
            null
        } catch (e: Exception) {
            e.rethrowIfCancellation().message
        }
    }
    LaunchedEffect(reload) {
        status = try {
            providers = JSONArray(bridge.io { providers() }).objects()
            activeModel = bridge.io { loadedModel() }
            tokenSaving = bridge.io { tokenSaving() }
            autoRouter = bridge.io { autoRouter() }
            routerModel = bridge.io { routerCloudModel() }
            usage = JSONObject(bridge.io { cloudUsage() })
            null
        } catch (e: Exception) {
            e.rethrowIfCancellation().message
        }
    }

    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.api_hub_title), style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.api_hub_note), style = MaterialTheme.typography.bodySmall)

            providers.forEach { p ->
                val id = p.getString("id")
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(p.getString("name"))
                        if (activeModel?.startsWith("cloud:$id/") == true) {
                            Text(stringResource(R.string.provider_in_use), color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.labelSmall)
                        }
                        Text(
                            "${p.getString("model")} · " + stringResource(
                                if (p.optBoolean("shield", true)) R.string.shield_on else R.string.shield_off,
                            ),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    TextButton(enabled = !busy, onClick = {
                        scope.launch {
                            busy = true
                            ok = null
                            status = try {
                                val k = vault.get("apihub_$id")
                                    ?: throw IllegalStateException(ctx.getString(R.string.key_missing))
                                bridge.io { useCloudModel(id, k) }
                                ok = String.format(runningCloudTemplate, p.getString("model"))
                                reload++
                                null
                            } catch (e: Exception) {
                                e.rethrowIfCancellation().message
                            }
                            busy = false
                        }
                    }) { Text(stringResource(R.string.use_provider)) }
                    TextButton(enabled = !busy, onClick = {
                        adding = JSONObject().put("id", id).put("name", p.getString("name")).put("base_url", p.getString("base_url"))
                        model = p.getString("model")
                        key = ""
                        shield = p.optBoolean("shield", true)
                        editing = true
                        modelChoices = emptyList()
                    }) { Text(stringResource(R.string.provider_edit)) }
                    TextButton(enabled = !busy, onClick = { confirmDelete = p }) {
                        Text(stringResource(R.string.delete))
                    }
                }
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(stringResource(R.string.token_saving_title), style = MaterialTheme.typography.titleSmall)
                    Text(stringResource(R.string.token_saving_note), style = MaterialTheme.typography.bodySmall)
                }
                Switch(tokenSaving, { on ->
                    tokenSaving = on
                    scope.launch { bridge.io { setTokenSaving(on) } }
                })
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(stringResource(R.string.auto_router_title), style = MaterialTheme.typography.titleSmall)
                    Text(stringResource(R.string.auto_router_note), style = MaterialTheme.typography.bodySmall)
                }
                Switch(autoRouter, { on ->
                    autoRouter = on
                    scope.launch {
                        bridge.io { setAutoRouter(on) }
                        if (on) ensureRouterReady(ctx, bridge)
                        routerModel = bridge.io { routerCloudModel() }
                    }
                })
            }
            if (autoRouter) {
                Text(
                    routerModel?.removePrefix("cloud:") ?: stringResource(R.string.auto_router_no_provider),
                    style = MaterialTheme.typography.bodySmall,
                )
            }

            usage?.takeIf { it.length() > 0 }?.let { u ->
                val lineFmt = stringResource(R.string.cloud_usage_line)
                val lines = u.keys().asSequence().joinToString("\n") { id ->
                    val e = u.getJSONObject(id)
                    String.format(
                        lineFmt,
                        id,
                        e.getLong("requests"),
                        (e.getLong("chars_in") + e.getLong("chars_out")) / 4,
                    )
                }
                Text(
                    stringResource(R.string.cloud_usage_title) + "\n" + lines,
                    style = MaterialTheme.typography.bodySmall,
                )
            }

            if (adding == null) {
                var menu by remember { mutableStateOf(false) }
                Box {
                    OutlinedButton(onClick = { menu = true }) { Text(stringResource(R.string.add_provider)) }
                    DropdownMenu(menu, { menu = false }) {
                        presets.filter { pr -> providers.none { it.getString("id") == pr.getString("id") } }
                            .forEach { pr ->
                                DropdownMenuItem(
                                    text = {
                                        Column {
                                            Text(pr.getString("name"))
                                            Text(pr.optStringOrNull("note").orEmpty(), style = MaterialTheme.typography.bodySmall)
                                        }
                                    },
                                    onClick = {
                                        adding = pr
                                        editing = false
                                        modelChoices = emptyList()
                                        model = ""
                                        key = ""
                                        shield = true
                                        menu = false
                                    },
                                )
                            }
                    }
                }
            } else {
                val preset = adding!!
                Text(preset.getString("name"), style = MaterialTheme.typography.titleSmall)
                OutlinedTextField(
                    model, { model = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.model_id)) },
                    placeholder = { Text(stringResource(R.string.model_id_hint)) },
                    singleLine = true,
                )
                if (modelChoices.isNotEmpty()) {
                    var pick by remember { mutableStateOf(false) }
                    Box {
                        OutlinedButton(onClick = { pick = true }) { Text(stringResource(R.string.pick_model)) }
                        DropdownMenu(pick, { pick = false }) {
                            modelChoices.forEach { mid ->
                                DropdownMenuItem(text = { Text(mid) }, onClick = { model = mid; pick = false })
                            }
                        }
                    }
                }
                if (editing) Text(stringResource(R.string.key_blank_keeps), style = MaterialTheme.typography.bodySmall)
                OutlinedTextField(
                    key, { key = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.api_key)) },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(R.string.privacy_shield), style = MaterialTheme.typography.bodySmall)
                    }
                    Switch(shield, { shield = it })
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(enabled = !busy && (key.isNotBlank() || editing), onClick = {
                        scope.launch {
                            busy = true
                            ok = null
                            status = try {
                                val useKey = key.trim().ifBlank { vault.get("apihub_${preset.getString("id")}").orEmpty() }
                                val list = bridge.io {
                                    cloudModels(preset.getString("base_url"), useKey)
                                }
                                modelChoices = list.sorted().take(60)
                                ok = String.format(connectionOkTemplate, list.size)
                                null
                            } catch (e: Exception) {
                                e.rethrowIfCancellation().message
                            }
                            busy = false
                        }
                    }) { Text(stringResource(R.string.test_connection)) }
                    Button(enabled = !busy && model.isNotBlank() && (key.isNotBlank() || editing), onClick = {
                        if (!editing) consentFor = preset else {
                            // Editing an existing provider: same address keeps its saved consent.
                            scope.launch {
                                busy = true
                                ok = null
                                status = try {
                                    bridge.io {
                                        saveProvider(
                                            JSONObject()
                                                .put("id", preset.getString("id"))
                                                .put("name", preset.getString("name"))
                                                .put("base_url", preset.getString("base_url"))
                                                .put("model", model.trim())
                                                .put("shield", shield)
                                                .toString(),
                                        )
                                    }
                                    if (key.isNotBlank()) vault.put("apihub_${preset.getString("id")}", key.trim())
                                    adding = null
                                    editing = false
                                    key = ""
                                    reload++
                                    null
                                } catch (e: Exception) {
                                    e.rethrowIfCancellation().message
                                }
                                busy = false
                            }
                        }
                    }) { Text(stringResource(R.string.save)) }
                    TextButton(onClick = { adding = null; editing = false }) { Text(stringResource(R.string.cancel)) }
                }
            }

            AnimatedVisibility(ok != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
                Text(ok.orEmpty(), color = MaterialTheme.colorScheme.primary)
            }
            AnimatedVisibility(status != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis()))) {
                Text(status.orEmpty(), color = MaterialTheme.colorScheme.error, modifier = Modifier.liveRegionAnnounce())
            }
        }
    }

    consentFor?.let { preset ->
        AlertDialog(
            onDismissRequest = { consentFor = null },
            title = { Text(stringResource(R.string.consent_title, preset.getString("name"))) },
            text = { Text(stringResource(R.string.consent_body)) },
            confirmButton = {
                Button(onClick = {
                    consentFor = null
                    scope.launch {
                        busy = true
                        ok = null
                        status = try {
                            bridge.io {
                                saveProvider(
                                    JSONObject()
                                        .put("id", preset.getString("id"))
                                        .put("name", preset.getString("name"))
                                        .put("base_url", preset.getString("base_url"))
                                        .put("model", model.trim())
                                        .put("shield", shield)
                                        .toString(),
                                )
                                setCloudConsent(preset.getString("id"), true)
                            }
                            vault.put("apihub_${preset.getString("id")}", key.trim())
                            adding = null
                            key = ""
                            reload++
                            null
                        } catch (e: Exception) {
                            e.rethrowIfCancellation().message
                        }
                        busy = false
                    }
                }) { Text(stringResource(R.string.agree)) }
            },
            dismissButton = { TextButton({ consentFor = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }

    confirmDelete?.let { p ->
        AlertDialog(
            onDismissRequest = { confirmDelete = null },
            title = { Text(stringResource(R.string.delete_provider_title)) },
            text = { Text(stringResource(R.string.delete_provider_body, p.getString("name"))) },
            confirmButton = {
                Button(
                    onClick = {
                    confirmDelete = null
                    scope.launch {
                        val id = p.getString("id")
                        bridge.io { deleteProvider(id) }
                        vault.remove("apihub_$id")
                        reload++
                    }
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

/** Auto router: when it is on and no router cloud model is prepared yet,
 *  prepare the first connected provider that has consent and a saved key.
 *  Safe to call repeatedly; does nothing when there is no such provider. */
suspend fun ensureRouterReady(ctx: android.content.Context, bridge: CoreBridge) {
    runCatching {
        if (!bridge.io { autoRouter() } || bridge.io { routerCloudModel() } != null) return
        val vault = KeyVault(ctx)
        val providers = org.json.JSONArray(bridge.io { providers() })
        for (i in 0 until providers.length()) {
            val p = providers.getJSONObject(i)
            if (!p.optBoolean("consent", false)) continue
            val id = p.getString("id")
            val k = vault.get("apihub_$id") ?: continue
            bridge.io { setRouterCloud(id, k) }
            return
        }
    }
}
