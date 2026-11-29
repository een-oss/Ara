package ai.ara.app

import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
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
import kotlinx.coroutines.launch

/** Stable random id for this install (sent to ARA Cloud only for its daily quota). */
fun araCloudInstallId(ctx: Context): String {
    val p = ctx.getSharedPreferences("ara_ui_prefs", Context.MODE_PRIVATE)
    return p.getString("ara_cloud_install_id", null) ?: java.util.UUID.randomUUID().toString().also {
        p.edit().putString("ara_cloud_install_id", it).apply()
    }
}

/** Re-arms ARA Cloud at app start when the user turned it on earlier. */
suspend fun ensureOnlineReady(ctx: Context, bridge: CoreBridge) {
    runCatching {
        if (bridge.io { onlineMode() } && !bridge.io { onlineReady() }) {
            val id = araCloudInstallId(ctx)
            bridge.io { setOnlineMode(true, id) }
        }
    }
}

/**
 * Settings card for ARA Cloud, the optional online mode. Off by default;
 * turning it on shows a consent screen first. Blocked under Strict offline.
 */
@Composable
fun OnlineSection(bridge: CoreBridge, strictOffline: Boolean) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var on by remember { mutableStateOf(false) }
    var asking by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(strictOffline) { on = runCatching { bridge.io { onlineReady() } }.getOrDefault(false) }

    Card(Modifier.fillMaxWidth().padding(vertical = Spacing.xs)) {
        Column(Modifier.padding(Spacing.lg)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(stringResource(R.string.online_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.online_note), style = MaterialTheme.typography.bodySmall)
                }
                Switch(
                    checked = on && !strictOffline,
                    enabled = !strictOffline,
                    onCheckedChange = { want ->
                        error = null
                        if (want) asking = true else {
                            on = false
                            scope.launch { runCatching { bridge.io { setOnlineMode(false, "") } } }
                        }
                    },
                )
            }
            if (strictOffline) {
                Text(stringResource(R.string.online_strict_note), style = MaterialTheme.typography.bodySmall)
            }
            error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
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
                            .onSuccess { on = true }
                            .onFailure { error = it.message }
                    }
                }) { Text(stringResource(R.string.online_consent_accept)) }
            },
            dismissButton = {
                TextButton(onClick = { asking = false }) { Text(stringResource(R.string.online_consent_cancel)) }
            },
        )
    }
}

/** Friendly, translated text for an ARA Cloud error (`ara_cloud:<code>`);
 *  any other message is returned unchanged. */
fun onlineErrorMessage(ctx: Context, raw: String): String {
    val i = raw.indexOf("ara_cloud:")
    if (i < 0) return raw
    val res = when (raw.substring(i + "ara_cloud:".length).takeWhile { it.isLetter() || it == '_' }) {
        "user_quota" -> R.string.online_quota_used
        "slow_down", "ip_limit", "registration_closed", "busy" -> R.string.online_slow_down
        "global_cap" -> R.string.online_global_cap
        "disabled" -> R.string.online_disabled
        "too_long" -> R.string.online_too_long
        else -> R.string.online_failed
    }
    return ctx.getString(res)
}
