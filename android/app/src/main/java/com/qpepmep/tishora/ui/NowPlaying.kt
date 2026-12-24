package com.qpepmep.tishora.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.VolumeOff
import androidx.compose.material.icons.rounded.VolumeUp
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NowPlayingScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    onClose: () -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    BackHandler(onBack = onClose)
    val palette = LocalTishoraPalette.current
    val track = playback.currentTrack ?: return
    val isLiked = track.id in store.state.liked
    var showQueue by rememberSaveable { mutableStateOf(false) }
    var showSleep by rememberSaveable { mutableStateOf(false) }
    var dragValue by remember { mutableStateOf<Float?>(null) }
    var volumeDrag by remember { mutableStateOf<Float?>(null) }

    LaunchedEffect(track.id) { dragValue = null }

    val trackDurationMs = (track.duration * 1000.0).toLong()
    val totalMs = if (playback.durationMs > 0L) playback.durationMs else trackDurationMs
    val shownPos = (dragValue?.toLong() ?: playback.positionMs).coerceIn(0L, if (totalMs > 0L) totalMs else Long.MAX_VALUE)
    val sleepEndsAt = playback.sleepTimerEndsAt
    val sleepRemaining = sleepEndsAt?.let { (it - System.currentTimeMillis()).coerceAtLeast(0L) } ?: 0L

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        GlowBackdrop(
            modifier = Modifier.fillMaxSize(),
            topFraction = 0.20f,
            bottomFraction = 0.96f,
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .imePadding()
                .padding(horizontal = 18.dp),
        ) {
            // ---------------------------------------------------------- Верхняя панель
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CircleIconButton(
                    icon = Icons.Rounded.KeyboardArrowDown,
                    contentDescription = "Свернуть",
                    onClick = onClose,
                    background = palette.surface2,
                    bordered = true,
                    iconSize = 26.dp,
                )
                Column(
                    modifier = Modifier.weight(1f),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        "СЕЙЧАС ИГРАЕТ",
                        color = palette.text3,
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.SemiBold,
                        letterSpacing = 1.2.sp,
                    )
                    Text(
                        text = if (playback.currentIndex >= 0) "${playback.currentIndex + 1} из ${playback.queue.size}" else ProviderMeta.label(track.provider),
                        color = palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                        maxLines = 1,
                    )
                }
                CircleIconButton(
                    icon = Icons.Rounded.QueueMusic,
                    contentDescription = "Очередь",
                    onClick = { showQueue = true },
                    background = palette.surface2,
                    bordered = true,
                    tint = if (showQueue) palette.accent else null,
                    iconSize = 21.dp,
                )
            }
            Spacer(Modifier.height(8.dp))

            // ---------------------------------------------------------- Прокручиваемое содержимое
            Column(
                modifier = Modifier
                    .weight(1f)
                    .verticalScroll(rememberScrollState())
                    .padding(bottom = 12.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .widthIn(max = 420.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .padding(horizontal = 8.dp, vertical = 6.dp)
                            .fillMaxWidth()
                            .aspectRatio(1f)
                            .shadow(
                                elevation = 26.dp,
                                shape = RoundedCornerShape(30.dp),
                                ambientColor = palette.accent.copy(alpha = 0.28f),
                                spotColor = palette.accent.copy(alpha = 0.28f),
                            )
                            .border(1.dp, palette.accent.copy(alpha = 0.22f), RoundedCornerShape(30.dp)),
                    ) {
                        CoverArt(
                            cover = track.cover,
                            title = track.title,
                            modifier = Modifier.fillMaxSize(),
                            corner = 30.dp,
                        )
                    }
                }

                Spacer(Modifier.height(10.dp))
                FlowRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.Center,
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    val providerText = when (track.provider) {
                        "local" -> "Локальный файл"
                        "spotify" -> "Spotify · превью 30 секунд"
                        else -> ProviderMeta.label(track.provider)
                    }
                    SmallTag(providerText, accent = false)
                    if (playback.preview) {
                        Spacer(Modifier.width(6.dp))
                        SmallTag("Предпросмотр · полная версия с подпиской", accent = true)
                    }
                    if (track.album.isNotBlank()) {
                        Spacer(Modifier.width(6.dp))
                        SmallTag(track.album, accent = false)
                    }
                }

                Spacer(Modifier.height(8.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = track.title,
                            color = palette.text,
                            style = MaterialTheme.typography.headlineSmall,
                            fontWeight = FontWeight.Bold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(Modifier.height(3.dp))
                        Text(
                            text = track.artist.ifBlank { "Неизвестный исполнитель" },
                            color = palette.text2,
                            style = MaterialTheme.typography.bodyLarge,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    CircleIconButton(
                        icon = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                        contentDescription = if (isLiked) "Убрать из избранного" else "Мне нравится",
                        onClick = { vm.toggleLike(track) },
                        tint = if (isLiked) palette.accent else palette.text2,
                        background = palette.surface2,
                        bordered = true,
                    )
                }

                val error = playback.error
                if (error != null) {
                    Spacer(Modifier.height(10.dp))
                    ErrorBanner(
                        message = error.message,
                        modifier = Modifier.fillMaxWidth(),
                        actionLabel = error.externalUrl?.takeIf { it.isNotBlank() }?.let {
                            "Открыть в ${ProviderMeta.label(error.provider).ifBlank { "сервисе" }}"
                        },
                        onAction = { vm.openUrl(error.externalUrl) },
                        onDismiss = { vm.player.dismissError() },
                    )
                }

                Spacer(Modifier.height(12.dp))

                // Полоса перемотки
                Slider(
                    value = shownPos.toFloat(),
                    onValueChange = { dragValue = it },
                    onValueChangeFinished = {
                        dragValue?.let { vm.player.seekTo(it.toLong()) }
                        dragValue = null
                    },
                    valueRange = 0f..(if (totalMs > 0L) totalMs.toFloat() else 1f),
                    enabled = totalMs > 0L,
                    modifier = Modifier.fillMaxWidth(),
                    colors = SliderDefaults.colors(
                        thumbColor = palette.accent,
                        activeTrackColor = palette.accent,
                        inactiveTrackColor = palette.track,
                        activeTickColor = Color.Transparent,
                        inactiveTickColor = Color.Transparent,
                        disabledThumbColor = palette.text3,
                        disabledActiveTrackColor = palette.track,
                        disabledInactiveTrackColor = palette.track,
                    ),
                )
                Row(modifier = Modifier.fillMaxWidth()) {
                    Text(
                        PlayerManager.formatTime(shownPos),
                        color = if (dragValue != null) palette.accent else palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                    )
                    Spacer(Modifier.weight(1f))
                    Text(
                        if (totalMs > 0L) PlayerManager.formatTime(totalMs) else "—:—",
                        color = palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                    )
                }
                if (playback.isBuffering) {
                    Spacer(Modifier.height(4.dp))
                    Text(
                        "Загружаем поток…",
                        color = palette.accent,
                        style = MaterialTheme.typography.labelSmall,
                    )
                }

                Spacer(Modifier.height(6.dp))

                // Транспорт
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircleIconButton(
                        icon = Icons.Rounded.Shuffle,
                        contentDescription = if (playback.shuffle) "Перемешивание включено" else "Перемешивание выключено",
                        onClick = { vm.player.toggleShuffle() },
                        tint = if (playback.shuffle) palette.accent else palette.text2,
                        background = if (playback.shuffle) palette.accent.copy(alpha = 0.14f) else Color.Transparent,
                    )
                    CircleIconButton(
                        icon = Icons.Rounded.SkipPrevious,
                        contentDescription = "Предыдущий трек",
                        onClick = { vm.player.previous() },
                        tint = if (playback.hasPrevious) palette.text else palette.text3,
                        iconSize = 34.dp,
                    )
                    GlowPlayButton(
                        playing = playback.isPlaying,
                        loading = playback.isBuffering && !playback.isPlaying,
                        onClick = { vm.player.togglePlayPause() },
                        size = 70.dp,
                    )
                    CircleIconButton(
                        icon = Icons.Rounded.SkipNext,
                        contentDescription = "Следующий трек",
                        onClick = { vm.player.next() },
                        tint = palette.text,
                        iconSize = 34.dp,
                    )
                    val repeatOn = playback.repeat != "off"
                    CircleIconButton(
                        icon = if (playback.repeat == "one") Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                        contentDescription = when (playback.repeat) {
                            "one" -> "Повтор одного трека"
                            "all" -> "Повтор очереди"
                            else -> "Повтор выключен"
                        },
                        onClick = { vm.player.cycleRepeat() },
                        tint = if (repeatOn) palette.accent else palette.text2,
                        background = if (repeatOn) palette.accent.copy(alpha = 0.14f) else Color.Transparent,
                    )
                }

                Spacer(Modifier.height(8.dp))

                // Громкость
                val volume = (volumeDrag ?: playback.volume).coerceIn(0f, 1f)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    IconButton(
                        onClick = {
                            if (playback.volume > 0.01f) vm.player.setVolume(0f) else vm.player.setVolume(1f)
                        },
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(
                            imageVector = if (volume <= 0.01f) Icons.Rounded.VolumeOff else Icons.Rounded.VolumeUp,
                            contentDescription = if (volume <= 0.01f) "Включить звук" else "Выключить звук",
                            tint = palette.text2,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                    Slider(
                        value = volume,
                        onValueChange = { volumeDrag = it },
                        onValueChangeFinished = {
                            volumeDrag?.let { vm.player.setVolume(it) }
                            volumeDrag = null
                        },
                        valueRange = 0f..1f,
                        modifier = Modifier.weight(1f),
                        colors = SliderDefaults.colors(
                            thumbColor = palette.accent,
                            activeTrackColor = palette.accent,
                            inactiveTrackColor = palette.track,
                            activeTickColor = Color.Transparent,
                            inactiveTickColor = Color.Transparent,
                        ),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        "${(volume * 100).toInt()}%",
                        color = palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                        modifier = Modifier.width(38.dp),
                        textAlign = TextAlign.End,
                    )
                }

                Spacer(Modifier.height(6.dp))

                // Действия
                FlowRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    TishoraChip(
                        text = "Очередь · ${playback.queue.size}",
                        selected = false,
                        onClick = { showQueue = true },
                        leadingIcon = Icons.Rounded.QueueMusic,
                    )
                    TishoraChip(
                        text = if (sleepEndsAt != null) "Пауза через ${PlayerManager.formatTime(sleepRemaining)}" else "Таймер сна",
                        selected = sleepEndsAt != null,
                        onClick = { showSleep = true },
                        leadingIcon = Icons.Rounded.Bedtime,
                    )
                    TishoraChip(
                        text = "В плейлист",
                        selected = false,
                        onClick = { onAddToPlaylist(track) },
                        leadingIcon = Icons.Rounded.PlaylistAdd,
                    )
                    if (!track.externalUrl.isNullOrBlank()) {
                        TishoraChip(
                            text = "Открыть в ${ProviderMeta.shortLabel(track.provider)}",
                            selected = false,
                            onClick = { vm.openUrl(track.externalUrl) },
                            leadingIcon = Icons.Rounded.OpenInNew,
                        )
                    }
                }
            }
        }
    }

    if (showQueue) {
        QueueSheet(
            vm = vm,
            store = store,
            playback = playback,
            onDismiss = { showQueue = false },
        )
    }
    if (showSleep) {
        SleepTimerSheet(
            playback = playback,
            onSelect = { minutes ->
                vm.player.setSleepTimer(minutes)
                if (minutes > 0) vm.showMessage("Таймер сна: пауза через $minutes мин")
            },
            onDismiss = { showSleep = false },
        )
    }
}

@Composable
private fun SmallTag(text: String, accent: Boolean) {
    val palette = LocalTishoraPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(if (accent) palette.accent.copy(alpha = 0.15f) else palette.surface2)
            .padding(horizontal = 10.dp, vertical = 4.dp),
    ) {
        Text(
            text = text,
            color = if (accent) palette.accent else palette.text2,
            style = MaterialTheme.typography.labelSmall,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun QueueSheet(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    onDismiss: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.surface,
        contentColor = palette.text,
        dragHandle = { BottomSheetDefaults.DragHandle(color = palette.borderStrong) },
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 18.dp)
                .padding(bottom = 22.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    Text("Очередь", color = palette.text, style = MaterialTheme.typography.titleLarge)
                    Text(
                        "${pluralTracks(playback.queue.size)} · сейчас играет ${playback.currentTrack?.title ?: "—"}",
                        color = palette.text2,
                        style = MaterialTheme.typography.bodySmall,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = onDismiss, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Rounded.Close, contentDescription = "Закрыть", tint = palette.text2, modifier = Modifier.size(22.dp))
                }
            }
            Spacer(Modifier.height(6.dp))
            if (playback.queue.isEmpty()) {
                Text(
                    "Очередь пуста. Включите волну, плейлист или добавьте треки через меню «Ещё».",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(vertical = 18.dp),
                )
            } else {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState()),
                ) {
                    playback.queue.forEachIndexed { index, item ->
                        val current = index == playback.currentIndex
                        val shape = RoundedCornerShape(14.dp)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(shape)
                                .background(if (current) palette.accent.copy(alpha = 0.10f) else Color.Transparent)
                                .clickable {
                                    vm.player.playAt(index)
                                    onDismiss()
                                }
                                .padding(start = 6.dp, end = 2.dp, top = 6.dp, bottom = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            if (current) {
                                Icon(
                                    Icons.Rounded.GraphicEq,
                                    contentDescription = "Играет",
                                    tint = palette.accent,
                                    modifier = Modifier
                                        .padding(horizontal = 5.dp)
                                        .size(18.dp),
                                )
                            } else {
                                Text(
                                    (index + 1).toString().padStart(2, '0'),
                                    color = palette.text3,
                                    style = MaterialTheme.typography.labelSmall,
                                    modifier = Modifier.padding(horizontal = 7.dp),
                                )
                            }
                            CoverArt(cover = item.cover, title = item.title, modifier = Modifier.size(42.dp), corner = 10.dp)
                            Spacer(Modifier.width(10.dp))
                            Column(Modifier.weight(1f)) {
                                Text(
                                    item.title,
                                    color = if (current) palette.accent else palette.text,
                                    style = MaterialTheme.typography.bodyMedium,
                                    fontWeight = FontWeight.Medium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    item.artist.ifBlank { "Неизвестный исполнитель" },
                                    color = palette.text2,
                                    style = MaterialTheme.typography.bodySmall,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            IconButton(
                                onClick = { vm.player.removeQueueItem(index) },
                                modifier = Modifier.size(34.dp),
                            ) {
                                Icon(Icons.Rounded.Delete, contentDescription = "Убрать из очереди", tint = palette.text3, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        SecondaryButton(
                            text = "Очистить очередь",
                            onClick = {
                                vm.player.stopAndClear()
                                onDismiss()
                            },
                            modifier = Modifier.weight(1f),
                            tint = MaterialTheme.colorScheme.error,
                            compact = true,
                        )
                        PrimaryButton(
                            text = "Свернуть",
                            onClick = onDismiss,
                            modifier = Modifier.weight(1f),
                            compact = true,
                        )
                    }
                }
            }
        }
    }
}
