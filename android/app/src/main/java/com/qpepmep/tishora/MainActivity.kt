package com.qpepmep.tishora

import android.Manifest
import android.content.ComponentName
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import com.qpepmep.tishora.data.paletteFor
import com.qpepmep.tishora.playback.PlaybackService
import com.qpepmep.tishora.ui.TishoraRoot
import com.qpepmep.tishora.ui.TishoraTheme
import com.qpepmep.tishora.ui.openInBrowser

class MainActivity : ComponentActivity() {
    private val vm: AppViewModel by viewModels()

    private var controllerFuture: ListenableFuture<MediaController>? = null
    private var controller: MediaController? = null
    private var destroyed = false

    private val notificationPermissionLauncher =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        askNotificationPermissionIfNeeded()
        connectPlaybackService()
        setContent {
            val store by vm.store.collectAsStateWithLifecycle()
            TishoraTheme(palette = paletteFor(store.state.theme)) {
                val context = LocalContext.current
                val pickAudio = rememberLauncherForActivityResult(
                    contract = ActivityResultContracts.OpenMultipleDocuments(),
                ) { uris ->
                    if (!uris.isNullOrEmpty()) vm.importLocal(uris)
                }
                LaunchedEffect(Unit) {
                    vm.browserUrls.collect { url -> openInBrowser(context, url) }
                }
                TishoraRoot(
                    vm = vm,
                    onImportLocal = { pickAudio.launch(arrayOf("audio/*")) },
                )
            }
        }
    }

    private fun askNotificationPermissionIfNeeded() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            try {
                notificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
            } catch (_: Exception) {
            }
        }
    }

    /**
     * Подключаемся к PlaybackService как медиа-контроллер: без клиента Media3
     * не запускает сервис в foreground и не показывает уведомление плеера.
     */
    private fun connectPlaybackService() {
        val token = SessionToken(this, ComponentName(this, PlaybackService::class.java))
        val future = MediaController.Builder(this, token).buildAsync()
        controllerFuture = future
        future.addListener(
            {
                try {
                    val c = future.get()
                    if (destroyed) c.release() else controller = c
                } catch (_: Exception) {
                    // Сервис подключится при следующем запуске приложения.
                }
            },
            ContextCompat.getMainExecutor(this),
        )
    }

    override fun onDestroy() {
        destroyed = true
        try {
            controller?.release()
        } catch (_: Exception) {
        }
        controller = null
        controllerFuture = null
        super.onDestroy()
    }
}
