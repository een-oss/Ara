@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package ai.ara.app

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject

/** Friendly, translated text for an order error (`orders:<code>`). */
fun orderErrorMessage(ctx: Context, raw: String?): String {
    val r = raw.orEmpty()
    val i = r.indexOf("orders:")
    if (i < 0) return ctx.getString(R.string.order_err_network)
    val res = when (r.substring(i + "orders:".length).takeWhile { it.isLetter() || it == '_' }) {
        "slow_down", "ip_limit" -> R.string.order_err_slow
        "device_limit" -> R.string.order_err_device_limit
        "too_many_open" -> R.string.order_err_too_many_open
        "disabled", "busy" -> R.string.order_err_busy
        "not_found" -> R.string.order_err_not_found
        "bad_sent_from" -> R.string.order_err_sent_from
        "bad_contact", "bad_note", "too_long" -> R.string.order_err_too_long
        "bad_pow", "bad_challenge", "pow_reused" -> R.string.order_err_retry
        else -> R.string.order_err_generic
    }
    return ctx.getString(res)
}

private val METHODS = listOf(
    "vodafone_cash" to R.string.order_method_vodafone,
    "etisalat_cash" to R.string.order_method_etisalat,
    "binance" to R.string.order_method_binance,
    "other" to R.string.order_method_other,
)

/**
 * "I paid" section of the buy sheet. The buyer picks the payment method and
 * says where it was sent from; the order goes to the server, the admin
 * confirms the payment, and an approved order brings back the activation
 * code, which is filled into the code field. The manual device id / code
 * flow below it stays as it was.
 */
@Composable
fun OrderSection(bridge: CoreBridge, a: Addon, onApproved: (String) -> Unit) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    val prefs = remember { ctx.getSharedPreferences("ara_orders", Context.MODE_PRIVATE) }
    var orderId by remember(a.id) { mutableStateOf(prefs.getString("order_${a.id}", null)) }
    // idle | sending | pending | rejected | approved
    var state by remember(a.id) { mutableStateOf(if (orderId != null) "pending" else "idle") }
    var method by remember { mutableStateOf("vodafone_cash") }
    var sentFrom by remember { mutableStateOf("") }
    var contact by remember { mutableStateOf("") }
    var note by remember { mutableStateOf("") }
    var error by remember { mutableStateOf<String?>(null) }

    suspend fun check(): Boolean {
        val id = orderId ?: return false
        return try {
            val j = JSONObject(bridge.io { orderStatus(id) })
            when (j.optString("status")) {
                "approved" -> {
                    state = "approved"
                    j.optString("code").takeIf { it.isNotBlank() }?.let(onApproved)
                    prefs.edit().remove("order_${a.id}").apply()
                    true
                }
                "rejected" -> {
                    state = "rejected"
                    prefs.edit().remove("order_${a.id}").apply()
                    true
                }
                else -> false
            }
        } catch (e: Exception) {
            e.rethrowIfCancellation()
            error = orderErrorMessage(ctx, e.message)
            // An unknown order id is dropped so the buyer can start again.
            if (e.message.orEmpty().contains("orders:not_found")) {
                prefs.edit().remove("order_${a.id}").apply()
                orderId = null
                state = "idle"
            }
            false
        }
    }

    // While the order is pending, ask the server every 30 seconds.
    LaunchedEffect(state, orderId) {
        if (state == "pending" && orderId != null) {
            while (true) {
                error = null
                if (check()) break
                delay(30_000)
            }
        }
    }

    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.order_title), style = MaterialTheme.typography.titleSmall)
        when (state) {
            "pending" -> {
                Text(stringResource(R.string.order_pending), style = MaterialTheme.typography.bodySmall)
                orderId?.let { Text(stringResource(R.string.order_number, it), style = MaterialTheme.typography.bodySmall) }
                OutlinedButton(onClick = { scope.launch { error = null; check() } }) {
                    Text(stringResource(R.string.order_check_now))
                }
            }
            "approved" -> Text(stringResource(R.string.order_approved), color = MaterialTheme.colorScheme.primary)
            else -> {
                if (state == "rejected") {
                    Text(stringResource(R.string.order_rejected), color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall)
                }
                Text(stringResource(R.string.order_intro), style = MaterialTheme.typography.bodySmall)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    METHODS.forEach { (m, label) ->
                        FilterChip(selected = method == m, onClick = { method = m }, label = { Text(stringResource(label)) })
                    }
                }
                OutlinedTextField(
                    sentFrom, { if (it.length <= 80) sentFrom = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.order_sent_from)) },
                    supportingText = { Text(stringResource(R.string.order_sent_from_hint)) },
                    singleLine = true,
                )
                OutlinedTextField(
                    contact, { if (it.length <= 120) contact = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.order_contact)) },
                    singleLine = true,
                )
                OutlinedTextField(
                    note, { if (it.length <= 200) note = it }, Modifier.fillMaxWidth(),
                    label = { Text(stringResource(R.string.order_note)) },
                    maxLines = 3,
                )
                Text(stringResource(R.string.order_privacy), style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                Button(enabled = state != "sending" && sentFrom.isNotBlank(), onClick = {
                    scope.launch {
                        state = "sending"
                        error = null
                        try {
                            val plan = a.billingDays?.let { "${it}d" } ?: "lifetime"
                            val j = JSONObject(bridge.io { submitOrder(a.id, plan, method, sentFrom.trim(), contact.trim(), note.trim()) })
                            val id = j.getString("order_id")
                            prefs.edit().putString("order_${a.id}", id).apply()
                            orderId = id
                            state = "pending"
                        } catch (e: Exception) {
                            e.rethrowIfCancellation()
                            error = orderErrorMessage(ctx, e.message)
                            state = "idle"
                        }
                    }
                }) { Text(stringResource(if (state == "sending") R.string.order_sending else R.string.order_submit)) }
            }
        }
        error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
    }
}
