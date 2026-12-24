package com.qpepmep.tishora

import android.app.Application
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.SingletonImageLoader
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import com.qpepmep.tishora.data.TishoraRepository
import com.qpepmep.tishora.net.Http
import com.qpepmep.tishora.playback.PlayerManager

class TishoraApp : Application(), SingletonImageLoader.Factory {
    lateinit var repository: TishoraRepository
        private set
    lateinit var player: PlayerManager
        private set

    override fun onCreate() {
        super.onCreate()
        repository = TishoraRepository.get(this)
        player = PlayerManager.get(this)
    }

    override fun newImageLoader(context: PlatformContext): ImageLoader =
        ImageLoader.Builder(context)
            .components {
                add(OkHttpNetworkFetcherFactory(callFactory = { Http.client }))
            }
            .build()
}
