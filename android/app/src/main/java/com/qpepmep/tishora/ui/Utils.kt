package com.qpepmep.tishora.ui

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.isPlayable
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

/** Открывает ссылку в Custom Tabs, а при их отсутствии — в системном браузере. */
fun openInBrowser(context: Context, url: String) {
    val uri = try {
        Uri.parse(url)
    } catch (_: Exception) {
        return
    }
    try {
        val intent = CustomTabsIntent.Builder()
            .setShowTitle(true)
            .build()
        intent.launchUrl(context, uri)
        return
    } catch (_: Exception) {
    }
    try {
        val fallback = Intent(Intent.ACTION_VIEW, uri)
        if (context !is Activity) fallback.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(fallback)
    } catch (_: Exception) {
    }
}

fun greetingForNow(): String {
    val hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
    return when (hour) {
        in 5..11 -> "Доброе утро"
        in 12..17 -> "Добрый день"
        in 18..22 -> "Добрый вечер"
        else -> "Доброй ночи"
    }
}

fun formatSyncTime(ms: Long?): String {
    if (ms == null || ms <= 0L) return "ещё не синхронизировалось"
    val now = System.currentTimeMillis()
    val diff = now - ms
    if (diff in 0..60_000L) return "только что"
    if (diff in 0..3_600_000L) return "${diff / 60_000L} мин назад"
    val sameDay = try {
        val a = Calendar.getInstance().apply { timeInMillis = now }
        val b = Calendar.getInstance().apply { timeInMillis = ms }
        a.get(Calendar.YEAR) == b.get(Calendar.YEAR) && a.get(Calendar.DAY_OF_YEAR) == b.get(Calendar.DAY_OF_YEAR)
    } catch (_: Exception) {
        false
    }
    return try {
        val fmt = if (sameDay) SimpleDateFormat("HH:mm", Locale("ru")) else SimpleDateFormat("d MMM, HH:mm", Locale("ru"))
        fmt.format(Date(ms))
    } catch (_: Exception) {
        ""
    }
}

fun pluralTracks(n: Int): String {
    val mod100 = n % 100
    val mod10 = n % 10
    val word = when {
        mod100 in 11..14 -> "треков"
        mod10 == 1 -> "трек"
        mod10 in 2..4 -> "трека"
        else -> "треков"
    }
    return "$n $word"
}

fun pluralPlaylists(n: Int): String {
    val mod100 = n % 100
    val mod10 = n % 10
    val word = when {
        mod100 in 11..14 -> "плейлистов"
        mod10 == 1 -> "плейлист"
        mod10 in 2..4 -> "плейлиста"
        else -> "плейлистов"
    }
    return "$n $word"
}

fun nonPlayableReason(track: Track): String = when {
    track.isPlayable() -> ""
    track.provider == "spotify" -> "Spotify: для этого трека нет превью — полная версия доступна в приложении Spotify."
    track.provider == "local" -> "Локальный файл не найден на устройстве."
    else -> "Этот трек сейчас нельзя воспроизвести."
}
