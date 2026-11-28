@file:OptIn(androidx.compose.material3.ExperimentalMaterial3Api::class)
package ai.ara.app

import android.content.Context
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject

/**
 * Conversation history as a bottom sheet (code-review item 13, controls
 * spec 5): search always visible, grouped by date from the summary's
 * `updated_ms`, swipe-to-delete with an Undo snackbar (the real deletion
 * only happens when the snackbar times out), a long-press/overflow menu
 * with Rename (core `rename_conversation`) / Pin (local) / Delete, and a
 * "New chat" entry on top. Deleting the OPEN conversation resets the
 * chat screen (item 13). Confirmation is kept only for destructive
 * irreversible actions; swipe+Undo replaces it for single deletes.
 */
@Composable
fun HistorySheet(bridge: CoreBridge, onDismiss: () -> Unit, onOpen: (String?) -> Unit) {
    val ctx = LocalContext.current
    val session = ChatSession.get(ctx)
    val scope = rememberCoroutineScope()
    val snackbar = remember { SnackbarHostState() }
    var items by remember { mutableStateOf(emptyList<JSONObject>()) }
    var pinned by remember { mutableStateOf(readPinnedConvs(ctx)) }
    var query by rememberSaveable { mutableStateOf("") }
    var renameTarget by remember { mutableStateOf<JSONObject?>(null) }
    var reload by remember { mutableIntStateOf(0) }
    val undoLabel = stringResource(R.string.undo)

    LaunchedEffect(reload) { items = bridge.conversations().objects() }

    val startOfToday = remember { startOfTodayMs() }
    val shown = remember(items, query, pinned) {
        val filtered = if (query.isBlank()) items
        else items.filter { it.getString("title").contains(query, ignoreCase = true) }
        filtered.sortedWith(
            compareByDescending<JSONObject> { pinned.contains(it.getString("id")) }
                .thenByDescending { it.optLong("updated_ms", 0) },
        )
    }

    fun deleteWithUndo(c: JSONObject) {
        val id = c.getString("id")
        val title = c.getString("title")
        // Hide now, delete when the snackbar times out; Undo cancels.
        items = items.filterNot { it.getString("id") == id }
        scope.launch {
            val result = snackbar.showSnackbar(title, actionLabel = undoLabel)
            if (result == SnackbarResult.ActionPerformed) {
                reload++
            } else {
                runCatching { bridge.io { deleteConversation(id) } }
                // Item 13: deleting the OPEN conversation resets the chat.
                if (session.convId == id) session.openConversation(bridge, null)
                reload++
            }
        }
    }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Box {
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                Text(stringResource(R.string.history), style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(bottom = 8.dp))
                // Controls 2: "New chat" lives here too (and next to the input).
                Row(
                    Modifier.fillMaxWidth().clickable { onOpen(null) }.padding(vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(painterResource(R.drawable.ic_add), contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary)
                    Text(stringResource(R.string.new_chat), Modifier.padding(start = 8.dp),
                        color = MaterialTheme.colorScheme.primary)
                }
                HorizontalDivider()
                OutlinedTextField(
                    query, { query = it }, Modifier.fillMaxWidth().padding(vertical = 8.dp),
                    placeholder = { Text(stringResource(R.string.search_conversations)) }, singleLine = true,
                )
                if (shown.isEmpty()) {
                    Text(stringResource(R.string.no_conversations), Modifier.padding(vertical = 16.dp))
                }
                LazyColumn(Modifier.fillMaxWidth().padding(bottom = 24.dp)) {
                    var lastGroup = -1
                    shown.forEach { c ->
                        val group = dateGroup(c.optLong("updated_ms", 0), startOfToday)
                        if (group != lastGroup) {
                            lastGroup = group
                            item(key = "group-$group") {
                                Text(
                                    stringResource(
                                        when (group) {
                                            0 -> R.string.group_today
                                            1 -> R.string.group_yesterday
                                            2 -> R.string.group_this_week
                                            else -> R.string.group_older
                                        },
                                    ),
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(top = 10.dp, bottom = 2.dp),
                                )
                            }
                        }
                        item(key = c.getString("id")) {
                            ConversationRow(
                                c = c,
                                pinned = pinned.contains(c.getString("id")),
                                onOpen = { onOpen(c.getString("id")) },
                                onRename = { renameTarget = c },
                                onTogglePin = {
                                    pinned = togglePinnedConv(ctx, c.getString("id"))
                                },
                                onDelete = { deleteWithUndo(c) },
                            )
                        }
                    }
                }
            }
            SnackbarHost(snackbar, Modifier.align(Alignment.BottomCenter))
        }
    }

    renameTarget?.let { c ->
        var title by rememberSaveable(c.getString("id")) { mutableStateOf(c.getString("title")) }
        AlertDialog(
            onDismissRequest = { renameTarget = null },
            title = { Text(stringResource(R.string.rename_conversation)) },
            text = {
                OutlinedTextField(title, { title = it }, singleLine = true, modifier = Modifier.fillMaxWidth())
            },
            confirmButton = {
                Button({
                    val t = title.trim()
                    renameTarget = null
                    if (t.isNotEmpty()) {
                        scope.launch {
                            runCatching { bridge.io { renameConversation(c.getString("id"), t) } }
                            reload++
                        }
                    }
                }) { Text(stringResource(R.string.save)) }
            },
            dismissButton = { TextButton({ renameTarget = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

@Composable
private fun ConversationRow(
    c: JSONObject,
    pinned: Boolean,
    onOpen: () -> Unit,
    onRename: () -> Unit,
    onTogglePin: () -> Unit,
    onDelete: () -> Unit,
) {
    var menuOpen by remember { mutableStateOf(false) }
    val dismissState = rememberSwipeToDismissBoxState(
        confirmValueChange = { value ->
            if (value == SwipeToDismissBoxValue.EndToStart || value == SwipeToDismissBoxValue.StartToEnd) {
                onDelete()
                true
            } else {
                false
            }
        },
    )
    SwipeToDismissBox(
        state = dismissState,
        backgroundContent = {},
        modifier = Modifier.fillMaxWidth(),
    ) {
        Row(
            Modifier.fillMaxWidth().clickable(onClick = onOpen).padding(vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (pinned) {
                Icon(painterResource(R.drawable.ic_push_pin), contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.padding(end = 6.dp))
            }
            Column(Modifier.weight(1f)) {
                Text(c.getString("title"), maxLines = 1)
                Text(
                    stringResource(R.string.messages_count, c.optInt("message_count", 0)),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Box {
                Icon(painterResource(R.drawable.ic_more_vert),
                    contentDescription = stringResource(R.string.message_actions),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.clickable { menuOpen = true }.padding(8.dp))
                DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                    DropdownMenuItem(text = { Text(stringResource(R.string.rename_conversation)) },
                        onClick = { menuOpen = false; onRename() })
                    DropdownMenuItem(
                        text = { Text(stringResource(if (pinned) R.string.unpin else R.string.pin)) },
                        onClick = { menuOpen = false; onTogglePin() },
                    )
                    DropdownMenuItem(text = { Text(stringResource(R.string.delete)) },
                        onClick = { menuOpen = false; onDelete() })
                }
            }
        }
    }
}

// ---- Date grouping (pure, unit-tested) ----

/** 0 = today, 1 = yesterday, 2 = this week, 3 = older. [startOfTodayMs]
 *  is injected so tests control "now". */
fun dateGroup(updatedMs: Long, startOfTodayMs: Long): Int {
    val dayMs = 86_400_000L
    return when {
        updatedMs >= startOfTodayMs -> 0
        updatedMs >= startOfTodayMs - dayMs -> 1
        updatedMs >= startOfTodayMs - 7 * dayMs -> 2
        else -> 3
    }
}

fun startOfTodayMs(): Long {
    val cal = java.util.Calendar.getInstance()
    cal.set(java.util.Calendar.HOUR_OF_DAY, 0)
    cal.set(java.util.Calendar.MINUTE, 0)
    cal.set(java.util.Calendar.SECOND, 0)
    cal.set(java.util.Calendar.MILLISECOND, 0)
    return cal.timeInMillis
}

// ---- Local pin overlay (core has no pin concept) ----

private const val KEY_PINNED_CONVS = "pinned_conversations"

fun readPinnedConvs(ctx: Context): Set<String> =
    ctx.getSharedPreferences(VOICE_UI_PREFS, Context.MODE_PRIVATE)
        .getStringSet(KEY_PINNED_CONVS, emptySet()) ?: emptySet()

fun togglePinnedConv(ctx: Context, id: String): Set<String> {
    val current = readPinnedConvs(ctx).toMutableSet()
    if (!current.remove(id)) current.add(id)
    ctx.getSharedPreferences(VOICE_UI_PREFS, Context.MODE_PRIVATE).edit()
        .putStringSet(KEY_PINNED_CONVS, current).apply()
    return current
}

/** Shared prefs file name (same store the other UI prefs use). */
const val VOICE_UI_PREFS = "ara_ui_prefs"
