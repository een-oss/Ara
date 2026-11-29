package ai.ara.app

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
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
 * Connected third-party accounts (see docs/ACCOUNT_LINKING_DESIGN.md):
 * GitHub and Telegram first, more services later through the same Rust
 * validation path (`AraCore.connectAccount` — the core checks the token
 * against the service's own API once, then keeps only the metadata in
 * `accounts.json`). The token itself is stored in [KeyVault] (Android
 * Keystore-backed, excluded from backup) and never written to the Rust
 * data directory, exactly like API Hub provider keys and the Home
 * Assistant token. One account per service: connecting again replaces.
 *
 * The whole section is hidden under Strict offline: connecting an account
 * is definitionally a network call, so showing the form while the core
 * would refuse it before any socket opens would be a lie.
 */
@Composable
fun ConnectedAccountsSection(bridge: CoreBridge, strictOffline: Boolean) {
    if (strictOffline) return
    val ctx = LocalContext.current
    val vault = remember { KeyVault(ctx) }
    val scope = rememberCoroutineScope()
    var accounts by remember { mutableStateOf(emptyList<JSONObject>()) }
    var tokens by remember { mutableStateOf(mapOf<String, String>()) }
    var chatIds by remember { mutableStateOf(mapOf<String, String>()) }
    var status by remember { mutableStateOf<Pair<String, String>?>(null) } // service -> error
    var busy by remember { mutableStateOf<String?>(null) }
    var reload by remember { mutableIntStateOf(0) }

    LaunchedEffect(reload) {
        status = try {
            accounts = JSONArray(bridge.io { accounts() }).objects()
            null
        } catch (e: Exception) {
            "" to e.rethrowIfCancellation().message.orEmpty()
        }
    }

    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.accounts_title), style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.accounts_note), style = MaterialTheme.typography.bodySmall)

            listOf(
                Triple("github", R.string.account_github_token, R.string.account_github_hint),
                Triple("telegram", R.string.account_telegram_token, R.string.account_telegram_hint),
            ).forEach { (service, labelRes, hintRes) ->
                val connected = accounts.firstOrNull { it.getString("service") == service }
                val label = connected?.getString("label").orEmpty()
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    if (connected != null) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Column(Modifier.weight(1f)) {
                                Text(label)
                                Text(
                                    stringResource(R.string.account_connected_as, connected.getString("display")),
                                    style = MaterialTheme.typography.bodySmall,
                                )
                            }
                            OutlinedButton(enabled = busy == null, onClick = {
                                scope.launch {
                                    busy = service
                                    status = try {
                                        bridge.io { disconnectAccount(service) }
                                        vault.remove("account_$service")
                                        vault.remove("account_${service}_chat_id")
                                        reload++
                                        null
                                    } catch (e: Exception) {
                                        service to e.rethrowIfCancellation().message.orEmpty()
                                    }
                                    busy = null
                                }
                            }) { Text(stringResource(R.string.account_disconnect)) }
                        }
                    } else {
                        OutlinedTextField(
                            tokens[service].orEmpty(),
                            { tokens = tokens + (service to it) },
                            Modifier.fillMaxWidth(),
                            label = { Text(stringResource(labelRes)) },
                            placeholder = { Text(stringResource(hintRes)) },
                            singleLine = true,
                            visualTransformation = PasswordVisualTransformation(),
                        )
                        if (service == "telegram") {
                            OutlinedTextField(
                                chatIds[service].orEmpty(),
                                { v -> chatIds = chatIds + (service to v.filter { it.isDigit() || it == '-' }) },
                                Modifier.fillMaxWidth(),
                                label = { Text(stringResource(R.string.account_telegram_chat_id)) },
                                supportingText = { Text(stringResource(R.string.account_telegram_chat_hint)) },
                                singleLine = true,
                                keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(
                                    keyboardType = androidx.compose.ui.text.input.KeyboardType.Number),
                            )
                        }
                        Button(enabled = busy == null && !tokens[service].isNullOrBlank(), onClick = {
                            val token = tokens[service].orEmpty().trim()
                            scope.launch {
                                busy = service
                                status = try {
                                    bridge.io { connectAccount(service, token) }
                                    // The core validated it; only now does
                                    // the token earn a place in the vault.
                                    vault.put("account_$service", token)
                                    chatIds[service]?.takeIf { it.isNotBlank() }
                                        ?.let { vault.put("account_${service}_chat_id", it) }
                                    tokens = tokens - service
                                    reload++
                                    null
                                } catch (e: Exception) {
                                    service to e.rethrowIfCancellation().message.orEmpty()
                                }
                                busy = null
                            }
                        }) { Text(stringResource(R.string.account_connect)) }
                    }
                    AnimatedVisibility(
                        status?.first == service || (status?.first == "" && busy == null),
                        enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis())),
                    ) {
                        val (svc, msg) = status ?: ("" to "")
                        if (svc == service || svc == "") {
                            Text(msg, color = MaterialTheme.colorScheme.error, modifier = Modifier.liveRegionAnnounce())
                        }
                    }
                }
            }
        }
    }
}
