@file:OptIn(androidx.compose.material3.ExperimentalMaterial3Api::class)
package ai.ara.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

/**
 * The top bar's model-status chip opens this sheet (controls spec 2): the
 * installed models with a one-tap switch, plus "More models" which jumps
 * to the Models tab. Read-only for the catalog: downloads stay on the
 * Models screen.
 */
@Composable
fun ModelStatusSheet(bridge: CoreBridge, onDismiss: () -> Unit, onMoreModels: () -> Unit) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    val scope = rememberCoroutineScope()
    var models by remember { mutableStateOf<List<JSONObject>?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf<String?>(null) }
    // Owner request (2026-11-28): the chat-screen picker also offers the
    // configured API Hub providers, so switching local <-> cloud never
    // needs the trip through Settings.
    var providers by remember { mutableStateOf(emptyList<JSONObject>()) }
    var strictOff by remember { mutableStateOf(false) }
    val vault = remember { KeyVault(ctx) }

    LaunchedEffect(Unit) {
        runCatching { bridge.models("automatic", currentLanguageTag(), "general") }
            .onSuccess { data ->
                models = data.getJSONArray("models").objects()
                    .filter { it.getJSONObject("install").getString("state") == "installed" }
            }
            .onFailure { error = it.message ?: it.toString() }
        providers = runCatching {
            JSONArray(bridge.io { providers() }).objects()
        }.getOrDefault(emptyList())
        strictOff = runCatching { bridge.io { strictOffline() } }.getOrDefault(false)
    }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp).padding(bottom = 24.dp)) {
            Text(stringResource(R.string.models_title), style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.padding(bottom = 8.dp))
            when {
                error != null -> Text(error.orEmpty(), color = MaterialTheme.colorScheme.error)
                models == null -> LinearProgressIndicator(Modifier.fillMaxWidth().padding(vertical = 12.dp))
                models!!.isEmpty() -> Text(stringResource(R.string.no_models_installed),
                    modifier = Modifier.padding(vertical = 8.dp))
                else -> models!!.forEach { m ->
                    val id = m.getString("id")
                    val loaded = m.optBoolean("loaded")
                    Row(Modifier.fillMaxWidth().padding(vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(m.getString("display_name"))
                            Text(m.getString("quantization"), style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        if (loaded) {
                            Text(stringResource(R.string.in_use), color = MaterialTheme.colorScheme.primary,
                                style = MaterialTheme.typography.bodySmall)
                        } else {
                            TextButton(enabled = busy == null, onClick = {
                                busy = id
                                scope.launch {
                                    runCatching { bridge.io { loadModel(id) } }
                                    session.refreshLoaded(bridge)
                                    busy = null
                                    onDismiss()
                                }
                            }) { Text(stringResource(R.string.use_model)) }
                        }
                    }
                }
            }
            if (providers.isNotEmpty()) {
                Text(
                    stringResource(R.string.models_cloud_section),
                    style = MaterialTheme.typography.titleSmall,
                    modifier = Modifier.padding(top = 14.dp, bottom = 4.dp),
                )
                providers.forEach { p ->
                    val id = p.getString("id")
                    Row(Modifier.fillMaxWidth().padding(vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(p.getString("name"))
                            Text(
                                p.getString("model") + " · " + stringResource(
                                    if (p.optBoolean("shield", true)) R.string.shield_on else R.string.shield_off,
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        TextButton(
                            // A4: strict offline blocks every cloud call.
                            enabled = busy == null && !strictOff,
                            onClick = {
                                busy = "cloud:$id"
                                scope.launch {
                                    runCatching {
                                        val k = vault.get("apihub_$id")
                                            ?: error(ctx.getString(R.string.key_missing))
                                        bridge.io { useCloudModel(id, k) }
                                    }
                                    session.refreshLoaded(bridge)
                                    busy = null
                                    onDismiss()
                                }
                            },
                        ) { Text(stringResource(R.string.use_model)) }
                    }
                }
                if (strictOff) {
                    Text(
                        stringResource(R.string.store_offline_note),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            Button(onMoreModels, Modifier.fillMaxWidth().padding(top = 12.dp)) {
                Text(stringResource(R.string.more_models))
            }
        }
    }
}
