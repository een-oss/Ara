package ai.ara.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import androidx.compose.ui.unit.dp

/**
 * Owner request (2026-11-28, with his reference screenshot): the model
 * switcher lives ON the chat input bar - a compact chip showing the
 * current model with a chevron; tapping opens a dropdown with the
 * installed on-device models and the configured API Hub providers in one
 * list (group headers between them, check mark on the active one), then
 * "More models" (Models tab) and "Connect API" (Settings > API Hub) at
 * the bottom. Adding providers/keys stays in Settings. Replaces the
 * earlier top-bar status sheet (controls spec 2); downloads stay on the
 * Models screen.
 */
@Composable
fun ModelPickerMenu(bridge: CoreBridge, onMoreModels: () -> Unit, onConnectApi: () -> Unit) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    val scope = rememberCoroutineScope()

    var expanded by remember { mutableStateOf(false) }
    var models by remember { mutableStateOf(emptyList<JSONObject>()) }
    var providers by remember { mutableStateOf(emptyList<JSONObject>()) }
    var strictOff by remember { mutableStateOf(false) }
    val vault = remember { KeyVault(ctx) }
    var onlineOn by remember { mutableStateOf(false) }
    var asking by remember { mutableStateOf(false) }
    var onlineError by remember { mutableStateOf<String?>(null) }

    // Fresh state every time the menu opens (installs and provider edits
    // happen on other screens while this composable stays alive).
    // currentLanguageTag() is @Composable; hoist it out of the effect.
    val langTag = currentLanguageTag()
    LaunchedEffect(expanded, session.loaded) {
        onlineOn = runCatching { bridge.io { onlineReady() } }.getOrDefault(false)
    }
    LaunchedEffect(expanded) {
        if (!expanded) return@LaunchedEffect
        models = runCatching { bridge.models("automatic", langTag, "general") }
            .map { data ->
                data.getJSONArray("models").objects()
                    .filter { it.getJSONObject("install").getString("state") == "installed" }
            }
            .getOrDefault(emptyList())
        providers = runCatching {
            JSONArray(bridge.io { providers() }).objects()
        }.getOrDefault(emptyList())
        strictOff = runCatching { bridge.io { strictOffline() } }.getOrDefault(false)
    }

    fun activate(id: String) {
        expanded = false
        scope.launch {
            runCatching {
                if (id.startsWith("cloud:")) {
                    val pid = id.removePrefix("cloud:")
                    val k = vault.get("apihub_$pid")
                        ?: error(ctx.getString(R.string.key_missing))
                    bridge.io { useCloudModel(pid, k) }
                } else {
                    bridge.io { loadModel(id) }
                }
            }
            session.refreshLoaded(bridge)
        }
    }

    val loaded = session.loaded
    val showCloud = loaded == null && onlineOn
    Box {
        TextButton(onClick = { expanded = true }) {
            Icon(
                painterResource(
                    if (showCloud || loaded?.startsWith("cloud:") == true) R.drawable.ic_cloud
                    else R.drawable.ic_smartphone,
                ),
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = if (showCloud || loaded?.startsWith("cloud:") == true) MaterialTheme.colorScheme.tertiary
                else MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Text(
                loaded?.removePrefix("cloud:")
                    ?: if (showCloud) "ARA Cloud" else stringResource(R.string.no_model_loaded),
                style = MaterialTheme.typography.labelMedium,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(start = Spacing.xs),
            )
            Text("▾", style = MaterialTheme.typography.labelMedium)
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            Column(Modifier.padding(horizontal = Spacing.md, vertical = Spacing.xs)) {
                Text(
                    stringResource(R.string.model_picker_device),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            models.forEach { m ->
                val id = m.getString("id")
                val name = m.getString("name")
                val active = loaded == id
                DropdownMenuItem(
                    text = {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                if (active) "✓" else "",
                                Modifier.width(Spacing.lg),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            Text(name, style = MaterialTheme.typography.bodyMedium)
                        }
                    },
                    onClick = { if (!active) activate(id) else expanded = false },
                )
            }
            DropdownMenuItem(
                // Strict offline blocks every cloud call.
                enabled = !strictOff,
                text = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            if (onlineOn) "✓" else "",
                            Modifier.width(Spacing.lg),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Text("ARA Cloud", style = MaterialTheme.typography.bodyMedium)
                    }
                },
                onClick = {
                    expanded = false
                    onlineError = null
                    if (!onlineOn) asking = true
                },
            )
            if (providers.isNotEmpty()) {
                HorizontalDivider()
                Column(Modifier.padding(horizontal = Spacing.md, vertical = Spacing.xs)) {
                    Text(
                        stringResource(R.string.models_cloud_section),
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                providers.forEach { p ->
                    val id = p.getString("id")
                    val active = loaded?.startsWith("cloud:$id/") == true
                    DropdownMenuItem(
                        // A4: strict offline blocks every cloud call.
                        enabled = !strictOff,
                        text = {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    if (active) "✓" else "",
                                    Modifier.width(Spacing.lg),
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.primary,
                                )
                                Text(
                                    "${p.getString("name")} · ${p.getString("model")}",
                                    style = MaterialTheme.typography.bodyMedium,
                                )
                            }
                        },
                        onClick = { if (!active) activate("cloud:$id") else expanded = false },
                    )
                }
            }
            HorizontalDivider()
            DropdownMenuItem(
                text = { Text(stringResource(R.string.more_models)) },
                onClick = { expanded = false; onMoreModels() },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.model_picker_connect)) },
                onClick = { expanded = false; onConnectApi() },
            )
        }
    }

    if (asking) {
        AlertDialog(
            onDismissRequest = { asking = false },
            title = { Text(stringResource(R.string.online_consent_title)) },
            text = { Text(stringResource(R.string.online_consent_body)) },
            confirmButton = {
                TextButton(onClick = {
                    asking = false
                    scope.launch {
                        runCatching { bridge.io { setOnlineMode(true, araCloudInstallId(ctx)) } }
                            .onSuccess { onlineOn = true }
                            .onFailure { onlineError = it.message }
                        session.refreshLoaded(bridge)
                    }
                }) { Text(stringResource(R.string.online_consent_accept)) }
            },
            dismissButton = {
                TextButton(onClick = { asking = false }) { Text(stringResource(R.string.online_consent_cancel)) }
            },
        )
    }
}
