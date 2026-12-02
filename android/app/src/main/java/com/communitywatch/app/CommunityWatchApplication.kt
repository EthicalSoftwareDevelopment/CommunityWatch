package com.communitywatch.app

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.os.Build
import dagger.hilt.android.HiltAndroidApp
import org.maplibre.android.MapLibre

/**
 * Application entry point and Hilt dependency-injection root.
 *
 * Also registers the notification channels used by the always-on
 * [com.communitywatch.app.service.WatchForegroundService].
 */
@HiltAndroidApp
class CommunityWatchApplication : Application() {

    override fun onCreate() {
        super.onCreate()
        // MapLibre must be initialised before any MapView is created.
        MapLibre.getInstance(this)
        createNotificationChannels()
    }

    private fun createNotificationChannels() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val manager = getSystemService(NotificationManager::class.java)

        val service = NotificationChannel(
            CHANNEL_SERVICE,
            getString(R.string.channel_service_name),
            NotificationManager.IMPORTANCE_LOW,
        ).apply { description = getString(R.string.channel_service_desc) }

        // Panic alerts must break through Do Not Disturb (NFR: panic reliability).
        val alerts = NotificationChannel(
            CHANNEL_ALERTS,
            getString(R.string.channel_alerts_name),
            NotificationManager.IMPORTANCE_HIGH,
        ).apply { description = getString(R.string.channel_alerts_desc) }

        manager.createNotificationChannels(listOf(service, alerts))
    }

    companion object {
        const val CHANNEL_SERVICE = "communitywatch.service"
        const val CHANNEL_ALERTS = "communitywatch.alerts"
    }
}
