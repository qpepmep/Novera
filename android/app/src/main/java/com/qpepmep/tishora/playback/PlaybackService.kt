package com.qpepmep.tishora.playback

import android.content.Intent
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.DefaultMediaNotificationProvider
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.qpepmep.tishora.R

/** Фоновый сервис воспроизведения: держит MediaSession и системное уведомление плеера. */
@androidx.annotation.OptIn(UnstableApi::class)
class PlaybackService : MediaSessionService() {
    private var playerManager: PlayerManager? = null

    override fun onCreate() {
        super.onCreate()
        val manager = PlayerManager.get(applicationContext)
        playerManager = manager
        val provider = DefaultMediaNotificationProvider.Builder(this).build()
        provider.setSmallIcon(R.drawable.ic_stat_tishora)
        setMediaNotificationProvider(provider)
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = playerManager?.session

    override fun onTaskRemoved(rootIntent: Intent?) {
        val manager = playerManager
        if (manager == null || !manager.state.value.isPlaying) {
            stopSelf()
        }
    }

    override fun onDestroy() {
        super.onDestroy()
    }
}
