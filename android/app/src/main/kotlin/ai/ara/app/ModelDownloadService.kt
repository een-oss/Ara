package ai.ara.app

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.ServiceCompat
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Foreground service (dataSync) that keeps large model downloads alive
 * with a visible, ongoing progress notification (code-review item 16).
 * The actual download coroutines stay in [ModelDownloads]; this service
 * only owns the foreground state and mirrors progress into a
 * notification, and re-enqueues unfinished downloads after a process
 * restart (auto-resume: the core continues from the bytes on disk).
 */
class ModelDownloadService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var watching = false

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_CANCEL) {
            intent.getStringExtra(EXTRA_ID)?.let { ModelDownloads.get().cancel(it) }
            return START_STICKY
        }
        intent?.getStringExtra(EXTRA_ID)?.let { id ->
            ModelDownloads.get().markPending(
                id,
                intent.getLongExtra(EXTRA_PARTIAL, 0L),
                intent.getLongExtra(EXTRA_TOTAL, 0L),
            )
        }
        // Re-enqueue everything unfinished. On a fresh start this is the
        // model just passed in; after the OS restarts a killed process the
        // intent is null and the persisted pending list is the only source.
        val bridge = CoreBridge.get(this)
        for ((id, p) in ModelDownloads.get().pending()) {
            ModelDownloads.get().startInternal(bridge, id, p.partial, p.total)
        }
        goForeground()
        watch()
        return START_STICKY
    }

    private fun goForeground() {
        ensureChannel()
        val n = buildNotification(getString(R.string.notif_downloading, ""), 0, 0, null)
        ServiceCompat.startForeground(
            this, NOTIF_ID, n,
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q)
                ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC else 0,
        )
    }

    private fun watch() {
        if (watching) return
        watching = true
        scope.launch {
            while (isActive) {
                val active = ModelDownloads.get().active
                if (active.isEmpty()) {
                    stopSelf()
                    break
                }
                val (id, dl) = active.entries.first()
                updateNotification(id, dl.done, dl.total)
                delay(750)
            }
        }
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }

    private fun buildNotification(title: String, done: Long, total: Long, cancelId: String?) =
        NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(title)
            .setContentText(if (total > 0) "${bytes(done)} / ${bytes(total)}" else null)
            .setProgress(if (total > 0) 100 else 0, if (total > 0) (done * 100 / total).toInt() else 0, total <= 0)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(openAppIntent())
            .apply {
                if (cancelId != null) {
                    addAction(0, getString(R.string.cancel), cancelIntent(cancelId))
                }
            }
            .build()

    private fun updateNotification(id: String, done: Long, total: Long) {
        val canNotify = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) ==
                PackageManager.PERMISSION_GRANTED
        if (!canNotify) return
        runCatching {
            NotificationManagerCompat.from(this).notify(
                NOTIF_ID,
                buildNotification(getString(R.string.notif_downloading, id), done, total, id),
            )
        }
    }

    private fun openAppIntent(): PendingIntent {
        val open = Intent(this, MainActivity::class.java)
            .setFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return PendingIntent.getActivity(
            this, 0, open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    private fun cancelIntent(id: String): PendingIntent {
        val cancel = Intent(this, ModelDownloadService::class.java)
            .setAction(ACTION_CANCEL).putExtra(EXTRA_ID, id)
        return PendingIntent.getService(
            this, id.hashCode(), cancel, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val mgr = getSystemService(NotificationManager::class.java) ?: return
        if (mgr.getNotificationChannel(CHANNEL_ID) != null) return
        mgr.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, getString(R.string.downloads_channel),
                NotificationManager.IMPORTANCE_LOW),
        )
    }

    companion object {
        const val ACTION_START = "ai.ara.app.action.START_MODEL_DOWNLOAD"
        const val ACTION_CANCEL = "ai.ara.app.action.CANCEL_MODEL_DOWNLOAD"
        const val EXTRA_ID = "model_id"
        const val EXTRA_PARTIAL = "partial_bytes"
        const val EXTRA_TOTAL = "total_bytes"
        private const val CHANNEL_ID = "model_downloads"
        private const val NOTIF_ID = 4242

        fun start(context: android.content.Context, id: String, partial: Long, total: Long) {
            val i = Intent(context, ModelDownloadService::class.java)
                .setAction(ACTION_START)
                .putExtra(EXTRA_ID, id).putExtra(EXTRA_PARTIAL, partial).putExtra(EXTRA_TOTAL, total)
            context.startForegroundService(i)
        }
    }
}

private fun bytes(v: Long): String {
    if (v <= 0) return "0 MB"
    val mb = v / 1024.0 / 1024.0
    return if (mb >= 1024) String.format(java.util.Locale.US, "%.1f GB", mb / 1024)
    else String.format(java.util.Locale.US, "%.0f MB", mb)
}
