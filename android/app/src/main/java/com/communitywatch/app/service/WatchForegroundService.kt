package com.communitywatch.app.service

import android.app.Notification
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.IBinder
import androidx.core.app.NotificationCompat
import com.communitywatch.app.CommunityWatchApplication
import com.communitywatch.app.MainActivity
import com.communitywatch.app.R
import com.communitywatch.app.p2p.P2PBridge
import dagger.hilt.android.AndroidEntryPoint
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import javax.inject.Inject

/**
 * Keeps the P2P node alive while the screen is locked (NFR-1).
 *
 * Started with `startForegroundService()`; returns [START_STICKY] so Android
 * restarts it after being killed. The suburb is supplied via intent extras by
 * the caller (the onboarding flow), and the node lifecycle is driven here so the
 * mesh survives the Activity being destroyed.
 *
 * NOTE: on some vendor skins (Samsung One UI, Xiaomi MIUI) even this can be
 * killed unless the user grants the battery-optimisation exemption — handled by
 * the onboarding wizard (Phase 3, task 3.9) and the `WorkManager` watchdog.
 */
@AndroidEntryPoint
class WatchForegroundService : Service() {

    @Inject
    lateinit var p2p: P2PBridge

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        startForeground(NOTIFICATION_ID, buildNotification())
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val suburbId = intent?.getStringExtra(EXTRA_SUBURB_ID)
        val secret = intent?.getByteArrayExtra(EXTRA_SUBURB_SECRET)
        if (suburbId != null && secret != null && p2p.isRunning == P2PBridge.State.STOPPED) {
            scope.launch {
                runCatching { p2p.start(suburbId, secret) }
            }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        scope.launch { runCatching { p2p.stop() } }
        scope.cancel()
        super.onDestroy()
    }

    private fun buildNotification(): Notification {
        val openApp = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        return NotificationCompat.Builder(this, CommunityWatchApplication.CHANNEL_SERVICE)
            .setContentTitle(getString(R.string.service_notification_title))
            .setContentText(getString(R.string.service_notification_text))
            .setSmallIcon(android.R.drawable.ic_menu_mylocation)
            .setOngoing(true)
            .setContentIntent(openApp)
            .build()
    }

    companion object {
        private const val NOTIFICATION_ID = 1001

        /** Intent extra: the stable suburb id. */
        const val EXTRA_SUBURB_ID = "com.communitywatch.app.extra.SUBURB_ID"

        /** Intent extra: the shared suburb secret. */
        const val EXTRA_SUBURB_SECRET = "com.communitywatch.app.extra.SUBURB_SECRET"

        /** Build an intent that starts the service for a given suburb. */
        fun intent(context: Context, suburbId: String, secret: ByteArray): Intent =
            Intent(context, WatchForegroundService::class.java)
                .putExtra(EXTRA_SUBURB_ID, suburbId)
                .putExtra(EXTRA_SUBURB_SECRET, secret)
    }
}

