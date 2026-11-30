@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package ai.ara.app

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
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
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

private val STEP_PRESETS = listOf(20, 50, 100)
private val MINUTE_PRESETS = listOf(30, 60, 240, 1440) // up to 24h
private val DELAY_PRESETS = listOf(15, 60, 180, 1440) // minutes: 15m, 1h, 3h, 24h

/** One-shot record so a denial is never re-asked (code-review item 5). */
private const val KEY_NOTIF_ASKED = "notif_permission_asked"

/**
 * Asks for the notification permission at the moment it is actually needed
 * - creating the first mission - with the mission as its own rationale,
 * instead of on every app start. Asked at most once: a denial is recorded
 * and respected; missions still run, only their completion notices are
 * silent (MissionWorker already checks the permission before notifying).
 */
@Composable
private fun rememberMissionNotifRequest(): () -> Unit {
    val ctx = LocalContext.current
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { }
    return {
        val prefs = ctx.getSharedPreferences("ara_ui_prefs", Context.MODE_PRIVATE)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ctx.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED &&
            !prefs.getBoolean(KEY_NOTIF_ASKED, false)
        ) {
            prefs.edit().putBoolean(KEY_NOTIF_ASKED, true).apply()
            launcher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
}

@Composable
fun MissionsScreen(bridge: CoreBridge) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    val requestNotifPermission = rememberMissionNotifRequest()
    val archivePrefs = remember { ctx.getSharedPreferences("ara_missions_archive", Context.MODE_PRIVATE) }
    var missions by remember { mutableStateOf(emptyList<JSONObject>()) }
    var scheduledTasks by remember { mutableStateOf(emptyList<JSONObject>()) }
    var personas by remember { mutableStateOf(emptyList<JSONObject>()) }
    var showCreate by remember { mutableStateOf(false) }
    var auditFor by remember { mutableStateOf<String?>(null) }
    var reload by remember { mutableIntStateOf(0) }
    var error by remember { mutableStateOf<String?>(null) }
    val arabic = isArabicLocale()

    LaunchedEffect(Unit) { personas = bridge.personas() }
    LaunchedEffect(reload) {
        val archived = archivePrefs.getStringSet("ids", emptySet()).orEmpty()
        // Archived ones are hidden; missions waiting for an approval go on top.
        missions = runCatching {
            bridge.io { JSONArray(missions()) }.objects()
                .filter { it.getString("id") !in archived }
                .sortedBy { if (it.getJSONArray("pending").length() > 0) 0 else 1 }
        }.getOrDefault(emptyList())
    }
    LaunchedEffect(reload) {
        // Only still-pending tasks: a fired one-shot task disables itself
        // and its mission already shows up below, so listing it here too
        // would just be a confusing, redundant duplicate.
        scheduledTasks = runCatching { bridge.io { JSONArray(scheduledTasks()) }.objects().filter { it.getBoolean("enabled") } }.getOrDefault(emptyList())
    }

    // Was previously launched with no try/catch at all: any failure here
    // (e.g. the core rejecting a stale mission id, or an FfiException from
    // runMissionStep) was an uncaught exception in a launched coroutine,
    // which crashes the whole app rather than showing an error.
    fun act(block: suspend () -> Unit) {
        scope.launch {
            try {
                block()
                error = null
            } catch (e: Exception) {
                error = e.rethrowIfCancellation().message
            }
            reload++
        }
    }

    // Theme spec D17: cap content width on tablets/foldables.
    LazyColumn(
        Modifier.fillMaxWidth().widthIn(max = 640.dp).padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Column(Modifier.padding(top = 16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(stringResource(R.string.missions_title), style = MaterialTheme.typography.headlineSmall)
                Text(stringResource(R.string.missions_note), style = MaterialTheme.typography.bodySmall)
            }
        }
        item { Button({ showCreate = true }) { Text(stringResource(R.string.new_mission)) } }
        item {
            AnimatedVisibility(
                error != null, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis())),
            ) {
                Text(error.orEmpty(), color = MaterialTheme.colorScheme.error, modifier = Modifier.liveRegionAnnounce())
            }
        }
        item { EventRulesSection(bridge) }
        if (scheduledTasks.isNotEmpty()) {
            item { Text(stringResource(R.string.scheduled_tasks_title), style = MaterialTheme.typography.titleMedium) }
            items(scheduledTasks, key = { it.getString("id") }) { t ->
                ScheduledTaskCard(
                    modifier = Modifier.animateItem(),
                    t = t,
                    onDelete = { act { bridge.io { deleteScheduledTask(t.getString("id")) } } },
                )
            }
        }
        if (missions.isEmpty()) item { Text(stringResource(R.string.no_missions)) }
        items(missions, key = { it.getString("id") }) { m ->
            MissionCard(
                modifier = Modifier.animateItem(),
                m = m,
                onPause = { act { bridge.io { setMissionStatus(m.getString("id"), "paused") }; MissionWorker.cancel(ctx, m.getString("id")) } },
                onResume = { act { bridge.io { setMissionStatus(m.getString("id"), "running") }; MissionWorker.enqueueNext(ctx, m.getString("id")) } },
                onCancel = { act { bridge.io { setMissionStatus(m.getString("id"), "cancelled") }; MissionWorker.cancel(ctx, m.getString("id")) } },
                onShowLog = { auditFor = m.getString("id") },
                onRetry = {
                    act {
                        val mins = (m.getJSONObject("budget").getLong("max_duration_ms") / 60000L).coerceAtLeast(1L).toUInt()
                        val id = bridge.io {
                            JSONObject(createMission(m.getString("goal"), m.optString("persona", "general"),
                                m.getJSONObject("budget").getInt("max_steps").toUInt(), mins))
                        }.getString("id")
                        MissionWorker.enqueueNext(ctx, id)
                        archivePrefs.edit().putStringSet("ids", (archivePrefs.getStringSet("ids", emptySet()).orEmpty() + m.getString("id"))).apply()
                    }
                },
                onArchive = {
                    act { archivePrefs.edit().putStringSet("ids", (archivePrefs.getStringSet("ids", emptySet()).orEmpty() + m.getString("id"))).apply() }
                },
                onCopy = { text ->
                    val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager
                    cm.setPrimaryClip(android.content.ClipData.newPlainText("ARA result", text))
                },
                onDecide = { approvalId, approve ->
                    act {
                        val callJson = bridge.io { decideMissionApproval(m.getString("id"), approvalId.toUInt(), approve) }
                        if (callJson != "null") {
                            val d = JSONObject(bridge.io { confirmAction(callJson, true) })
                            if (d.getString("outcome") == "run_on_host") {
                                val c = d.getJSONObject("call")
                                HostActions.run(ctx, c.getString("tool"), c.getJSONObject("arguments"))
                            }
                        }
                        if (approve) MissionWorker.enqueueNext(ctx, m.getString("id"))
                    }
                },
            )
        }
        item { Text("", Modifier.padding(bottom = 24.dp)) }
    }

    if (showCreate) CreateMissionDialog(
        personas = personas,
        arabic = arabic,
        onDismiss = { showCreate = false },
        onCreate = { goal, persona, steps, minutes, delayMinutes, repeatDaily ->
            showCreate = false
            // The permission is asked here - the moment notifications become
            // useful - never on app start (code-review item 5).
            requestNotifPermission()
            act {
                if (delayMinutes > 0) {
                    bridge.io {
                        createScheduledTask(
                            goal, persona, steps.toUInt(), minutes.toUInt(),
                            delayMinutes.toUInt(), if (repeatDaily) 1440u else 0u,
                        )
                    }
                } else {
                    val id = bridge.io { JSONObject(createMission(goal, persona, steps.toUInt(), minutes.toUInt())) }
                        .getString("id")
                    MissionWorker.enqueueNext(ctx, id)
                }
            }
        },
    )

    auditFor?.let { id ->
        AuditDialog(bridge, id, onDismiss = { auditFor = null })
    }
}

@Composable
private fun MissionCard(
    m: JSONObject,
    onPause: () -> Unit,
    onResume: () -> Unit,
    onCancel: () -> Unit,
    onShowLog: () -> Unit,
    onDecide: (Int, Boolean) -> Unit,
    onRetry: () -> Unit,
    onArchive: () -> Unit,
    onCopy: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val status = m.getString("status")
    val pending = m.getJSONArray("pending").objects()
    Card(modifier.fillMaxWidth()) {
        Column(
            Modifier.padding(14.dp).animateContentSize(tween(motionMillis())),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Text(m.getString("goal"), style = MaterialTheme.typography.titleMedium)
            Text(
                stringResource(R.string.mission_status_line, statusLabel(status), m.getInt("steps_done"), m.getJSONObject("budget").getInt("max_steps")),
                style = MaterialTheme.typography.bodySmall,
            )
            pending.forEach { a ->
                Card(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(a.getString("summary"), style = MaterialTheme.typography.bodyMedium)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button({ onDecide(a.getInt("id"), true) }) { Text(stringResource(R.string.approve)) }
                            OutlinedButton({ onDecide(a.getInt("id"), false) }) { Text(stringResource(R.string.decline)) }
                        }
                    }
                }
            }
            val plan = m.optJSONArray("plan")?.objects().orEmpty()
            if (plan.isNotEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(stringResource(R.string.mission_plan_title), style = MaterialTheme.typography.labelMedium)
                    plan.forEachIndexed { i, step ->
                        Text(
                            "${if (step.optBoolean("done")) "\u2705" else "\u25CB"} ${i + 1}. ${step.getString("description")}",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }
            val progress = m.optString("progress")
            if (progress.isNotBlank()) Text(progress, style = MaterialTheme.typography.bodyMedium)
            m.optString("result").takeIf { it.isNotBlank() }?.let {
                Text(stringResource(R.string.mission_result, it), style = MaterialTheme.typography.bodyMedium)
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                when (status) {
                    "running" -> TextButton(onPause) { Text(stringResource(R.string.pause)) }
                    "paused" -> TextButton(onResume) { Text(stringResource(R.string.resume_mission)) }
                }
                if (status == "running" || status == "paused") {
                    TextButton(onCancel) { Text(stringResource(R.string.cancel)) }
                }
                TextButton(onShowLog) { Text(stringResource(R.string.mission_log)) }
                if (status == "failed" || status == "budget_exhausted") {
                    TextButton(onRetry) { Text(stringResource(R.string.mission_retry)) }
                }
                m.optString("result").takeIf { it.isNotBlank() }?.let { r ->
                    TextButton({ onCopy(r) }) { Text(stringResource(R.string.mission_copy_result)) }
                }
                if (status != "running" && status != "paused") {
                    TextButton(onArchive) { Text(stringResource(R.string.mission_archive)) }
                }
            }
        }
    }
}

@Composable
private fun statusLabel(s: String): String = stringResource(
    when (s) {
        "running" -> R.string.mission_status_running
        "paused" -> R.string.mission_status_paused
        "completed" -> R.string.mission_status_completed
        "failed" -> R.string.mission_status_failed
        "cancelled" -> R.string.mission_status_cancelled
        else -> R.string.mission_status_budget_exhausted
    },
)

@Composable
private fun CreateMissionDialog(
    personas: List<JSONObject>,
    arabic: Boolean,
    onDismiss: () -> Unit,
    onCreate: (goal: String, persona: String, steps: Int, minutes: Int, delayMinutes: Int, repeatDaily: Boolean) -> Unit,
) {
    var goal by remember { mutableStateOf("") }
    var persona by remember { mutableStateOf("general") }
    var steps by remember { mutableStateOf(STEP_PRESETS[1]) }
    var minutes by remember { mutableStateOf(MINUTE_PRESETS[1]) }
    var scheduled by remember { mutableStateOf(false) }
    var delay by remember { mutableStateOf(DELAY_PRESETS[0]) }
    var repeatDaily by remember { mutableStateOf(false) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.new_mission)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(goal, { goal = it }, placeholder = { Text(stringResource(R.string.mission_goal_hint)) })
                if (personas.isNotEmpty()) {
                    Text(stringResource(R.string.mission_persona), style = MaterialTheme.typography.labelLarge)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        personas.forEach { p ->
                            FilterChip(
                                selected = persona == p.getString("id"),
                                onClick = { persona = p.getString("id") },
                                label = { Text(p.getString(if (arabic) "name_ar" else "name_en")) },
                            )
                        }
                    }
                }
                Text(stringResource(R.string.mission_max_steps), style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    STEP_PRESETS.forEach { v ->
                        FilterChip(selected = steps == v, onClick = { steps = v }, label = { Text("$v") })
                    }
                }
                Text(stringResource(R.string.mission_max_time), style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    MINUTE_PRESETS.forEach { v ->
                        FilterChip(
                            selected = minutes == v,
                            onClick = { minutes = v },
                            label = { Text(if (v >= 60) "${v / 60}h" else "${v}m") },
                        )
                    }
                }
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Switch(checked = scheduled, onCheckedChange = { scheduled = it })
                    Text(stringResource(R.string.mission_schedule_later))
                }
                AnimatedVisibility(
                    scheduled, enter = fadeIn(tween(motionMillis())), exit = fadeOut(tween(motionMillis())),
                ) {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(stringResource(R.string.mission_schedule_delay), style = MaterialTheme.typography.labelLarge)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            DELAY_PRESETS.forEach { v ->
                                FilterChip(
                                    selected = delay == v,
                                    onClick = { delay = v },
                                    label = { Text(if (v >= 60) "${v / 60}h" else "${v}m") },
                                )
                            }
                        }
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Switch(checked = repeatDaily, onCheckedChange = { repeatDaily = it })
                            Text(stringResource(R.string.mission_schedule_repeat_daily))
                        }
                    }
                }
            }
        },
        confirmButton = {
            Button(
                enabled = goal.isNotBlank(),
                onClick = { onCreate(goal.trim(), persona, steps, minutes, if (scheduled) delay else 0, scheduled && repeatDaily) },
            ) {
                Text(stringResource(R.string.start_mission))
            }
        },
        dismissButton = { TextButton(onDismiss) { Text(stringResource(R.string.cancel)) } },
    )
}

@Composable
private fun ScheduledTaskCard(t: JSONObject, onDelete: () -> Unit, modifier: Modifier = Modifier) {
    val repeating = t.getJSONObject("recurrence").getString("kind") == "repeating"
    Card(modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(t.getString("goal"), style = MaterialTheme.typography.titleMedium)
            val next = android.text.format.DateUtils.getRelativeTimeSpanString(
                t.getLong("next_fire_ms"), System.currentTimeMillis(), android.text.format.DateUtils.MINUTE_IN_MILLIS,
            )
            Text(
                stringResource(R.string.mission_schedule_next, next) +
                    if (repeating) " " + stringResource(R.string.mission_schedule_repeating) else "",
                style = MaterialTheme.typography.bodySmall,
            )
            TextButton(onDelete) { Text(stringResource(R.string.cancel)) }
        }
    }
}

@Composable
private fun AuditDialog(bridge: CoreBridge, id: String, onDismiss: () -> Unit) {
    var entries by remember { mutableStateOf(emptyList<JSONObject>()) }
    LaunchedEffect(id) { entries = bridge.io { JSONArray(missionAudit(id)) }.objects() }
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = { TextButton(onDismiss) { Text(stringResource(R.string.close)) } },
        title = { Text(stringResource(R.string.mission_log)) },
        text = {
            if (entries.isEmpty()) Text(stringResource(R.string.no_log_entries))
            LazyColumn {
                items(entries) { e ->
                    Text(
                        "${e.optString("event")}: ${e.optString("detail")}",
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(vertical = 3.dp),
                    )
                }
            }
        },
    )
}
