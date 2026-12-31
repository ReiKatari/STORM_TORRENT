package com.storm.torrent

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log

class TorrentForegroundService : Service() {

    companion object {
        private const val TAG = "StormTorrent"
        private const val CHANNEL_ID = "storm_torrent_transfers"
        private const val CHANNEL_NAME = "STORM TORRENT"
        private const val NOTIF_ID = 3001
        private const val WAKE_LOCK_TAG = "storm_torrent:transfer_wakelock"
        private const val WAKE_LOCK_MAX_MS = 4L * 60L * 60L * 1000L
        const val ACTION_START = "com.storm.torrent.action.FG_START"
        const val ACTION_UPDATE = "com.storm.torrent.action.FG_UPDATE"
        const val ACTION_STOP = "com.storm.torrent.action.FG_STOP"
        const val EXTRA_TEXT = "summary_text"

        fun setActive(context: Context, active: Boolean, summaryText: String) {
            if (!active) {
                runCatching {
                    context.stopService(Intent(context, TorrentForegroundService::class.java))
                }.onFailure { e ->
                    Log.d(TAG, "stopService failed: ${e.message}")
                }
                return
            }
            val intent = Intent(context, TorrentForegroundService::class.java).apply {
                action = ACTION_START
                putExtra(EXTRA_TEXT, summaryText)
            }
            runCatching {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
            }.onFailure { e ->
                Log.w(TAG, "startForegroundService failed: ${e.message}")
            }
        }

        fun updateSummary(context: Context, summaryText: String) {
            val intent = Intent(context, TorrentForegroundService::class.java).apply {
                action = ACTION_UPDATE
                putExtra(EXTRA_TEXT, summaryText)
            }
            runCatching {
                context.startService(intent)
            }.onFailure { e ->
                Log.d(TAG, "ACTION_UPDATE startService failed: ${e.message}")
            }
        }
    }

    private var wakeLock: PowerManager.WakeLock? = null
    private var isForegroundStarted: Boolean = false

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            releaseWakeLock()
            stopForegroundCompat()
            stopSelf()
            return START_NOT_STICKY
        }

        val summary = intent?.getStringExtra(EXTRA_TEXT)
            ?.trim()
            ?.takeIf { it.isNotEmpty() }
            ?: "Background torrent transfers active"
        val notification = buildNotification(summary)
        acquireWakeLockBounded()
        if (intent?.action == ACTION_UPDATE && isForegroundStarted) {
            val nm = getSystemService(NotificationManager::class.java)
            if (nm != null) {
                runCatching { nm.notify(NOTIF_ID, notification) }
                    .onFailure { e -> Log.d(TAG, "notify update failed: ${e.message}") }
            }
            return START_STICKY
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(NOTIF_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        } else {
            startForeground(NOTIF_ID, notification)
        }
        isForegroundStarted = true
        return START_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        releaseWakeLock()
        stopForegroundCompat()
        stopSelf(startId)
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        releaseWakeLock()
        stopForegroundCompat()
        super.onDestroy()
    }

    private fun acquireWakeLockBounded() {
        runCatching {
            if (wakeLock == null) {
                val pm = getSystemService(Context.POWER_SERVICE) as? PowerManager ?: return
                wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, WAKE_LOCK_TAG).apply {
                    setReferenceCounted(false)
                }
            }
            wakeLock?.acquire(WAKE_LOCK_MAX_MS)
        }.onFailure { e ->
            Log.w(TAG, "wakeLock acquire failed: ${e.message}")
        }
    }

    private fun releaseWakeLock() {
        runCatching {
            if (wakeLock?.isHeld == true) {
                wakeLock?.release()
            }
        }.onFailure { e ->
            Log.d(TAG, "wakeLock release failed: ${e.message}")
        }
        wakeLock = null
    }

    private fun stopForegroundCompat() {
        isForegroundStarted = false
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            stopForeground(STOP_FOREGROUND_REMOVE)
        } else {
            @Suppress("DEPRECATION")
            stopForeground(true)
        }
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(NotificationManager::class.java) ?: return
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val ch = NotificationChannel(
                    CHANNEL_ID,
                    CHANNEL_NAME,
                    NotificationManager.IMPORTANCE_LOW
                ).apply {
                    description = "Background torrent downloads and seeding"
                    setShowBadge(false)
                    enableLights(false)
                    enableVibration(false)
                }
                nm.createNotificationChannel(ch)
            }
        }
    }

    private fun buildNotification(summary: String): Notification {
        val launchIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val piFlags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        val pendingIntent = PendingIntent.getActivity(this, 0, launchIntent, piFlags)

        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        return builder
            .setContentTitle("STORM TORRENT")
            .setContentText(summary)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentIntent(pendingIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .build()
    }
}
