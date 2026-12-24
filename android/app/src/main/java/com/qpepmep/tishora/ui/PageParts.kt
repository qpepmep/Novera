package com.qpepmep.tishora.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.isPlayable
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager

@Composable
fun PageHeader(
    title: String,
    eyebrow: String? = null,
    subtitle: String? = null,
    onBack: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
    trailing: (@Composable RowScope.() -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    Row(
        modifier = modifier
            .fillMaxWidth()
            .padding(start = if (onBack != null) 8.dp else 18.dp, end = 10.dp, top = 10.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onBack != null) {
            CircleIconButton(
                icon = Icons.Rounded.ArrowBack,
                contentDescription = "Назад",
                onClick = onBack,
                background = palette.surface2,
                bordered = true,
                iconSize = 20.dp,
            )
            Spacer(Modifier.width(8.dp))
        }
        Column(Modifier.weight(1f)) {
            if (eyebrow != null) {
                Text(
                    text = eyebrow.uppercase(),
                    color = palette.accent,
                    style = MaterialTheme.typography.labelSmall,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 1.1.sp,
                )
                Spacer(Modifier.height(2.dp))
            }
            Text(
                text = title,
                color = palette.text,
                style = MaterialTheme.typography.headlineMedium,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (subtitle != null) {
                Spacer(Modifier.height(3.dp))
                Text(
                    text = subtitle,
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (trailing != null) {
            Spacer(Modifier.width(8.dp))
            trailing()
        }
    }
}

@Composable
fun PlayCircleButton(
    playing: Boolean,
    loading: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    size: Dp = 56.dp,
    enabled: Boolean = true,
    icon: androidx.compose.ui.graphics.vector.ImageVector? = null,
) {
    val palette = LocalTishoraPalette.current
    val bg = if (enabled) palette.accent else palette.surface3
    val fg = if (enabled) palette.onAccent else palette.text3
    Box(
        modifier = modifier
            .size(size)
            .clip(CircleShape)
            .background(bg)
            .clickable(enabled = enabled && !loading, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        when {
            loading -> CircularProgressIndicator(
                modifier = Modifier.size(size * 0.42f),
                color = fg,
                strokeWidth = 2.4.dp,
            )
            icon != null -> Icon(icon, contentDescription = null, tint = fg, modifier = Modifier.size(size * 0.52f))
            else -> Icon(
                imageVector = if (playing) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                contentDescription = if (playing) "Пауза" else "Играть",
                tint = fg,
                modifier = Modifier.size(size * 0.62f),
            )
        }
    }
}

/** Большая кнопка «играть» с мягким акцентным ореолом. */
@Composable
fun GlowPlayButton(
    playing: Boolean,
    loading: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    size: Dp = 60.dp,
    enabled: Boolean = true,
) {
    val palette = LocalTishoraPalette.current
    Box(modifier = modifier, contentAlignment = Alignment.Center) {
        Box(
            modifier = Modifier
                .size(size + 18.dp)
                .clip(CircleShape)
                .background(
                    Brush.radialGradient(
                        listOf(palette.accent.copy(alpha = 0.26f), Color.Transparent),
                    ),
                ),
        )
        PlayCircleButton(
            playing = playing,
            loading = loading,
            onClick = onClick,
            size = size,
            enabled = enabled,
        )
    }
}

/** Список треков с едиными действиями: воспроизведение, лайк, очередь, плейлисты. */
@Composable
fun TrackListSection(
    tracks: List<Track>,
    store: Store,
    playback: PlaybackUiState,
    vm: AppViewModel,
    onAddToPlaylist: (Track) -> Unit,
    modifier: Modifier = Modifier,
    showIndex: Boolean = false,
    showProvider: Boolean = false,
    showCovers: Boolean = false,
    onRemoveFromPlaylist: ((Track) -> Unit)? = null,
    onShowAll: (() -> Unit)? = null,
    onShowAllLabel: String = "Показать все",
    limit: Int = Int.MAX_VALUE,
    emptyText: String? = null,
    emptyContent: (@Composable () -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    Column(modifier = modifier.fillMaxWidth()) {
        if (tracks.isEmpty()) {
            if (emptyContent != null) {
                emptyContent()
            } else if (emptyText != null) {
                Text(
                    text = emptyText,
                    color = palette.text3,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 12.dp),
                )
            }
        } else {
            val visible = if (tracks.size > limit) tracks.take(limit) else tracks
            visible.forEachIndexed { idx, track ->
                PlayableTrackItem(
                    track = track,
                    contextTracks = tracks,
                    index = if (showIndex) idx + 1 else null,
                    store = store,
                    playback = playback,
                    vm = vm,
                    showProvider = showProvider,
                    onAddToPlaylist = onAddToPlaylist,
                    onRemoveFromPlaylist = onRemoveFromPlaylist,
                )
            }
            if (tracks.size > limit && onShowAll != null) {
                Text(
                    text = "$onShowAllLabel (${tracks.size})",
                    color = palette.accent,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier
                        .padding(horizontal = 10.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .clickable(onClick = onShowAll)
                        .padding(horizontal = 8.dp, vertical = 10.dp),
                )
            }
        }
    }
}

/** Одна строка трека со всеми действиями — для списков и LazyColumn. */
@Composable
fun PlayableTrackItem(
    track: Track,
    contextTracks: List<Track>,
    store: Store,
    playback: PlaybackUiState,
    vm: AppViewModel,
    modifier: Modifier = Modifier,
    index: Int? = null,
    showProvider: Boolean = false,
    onAddToPlaylist: (Track) -> Unit,
    onRemoveFromPlaylist: ((Track) -> Unit)? = null,
) {
    val isCurrent = playback.currentTrack?.id == track.id
    TrackRow(
        track = track,
        modifier = modifier,
        index = index,
        isCurrent = isCurrent,
        isPlaying = isCurrent && playback.isPlaying,
        isLiked = track.id in store.state.liked,
        showProvider = showProvider,
        onClick = {
            if (track.isPlayable()) {
                vm.player.play(contextTracks, track.id)
            } else {
                vm.showMessage(nonPlayableReason(track))
                if (track.provider == "spotify") vm.openUrl(track.externalUrl)
            }
        },
        onLike = { vm.toggleLike(track) },
        onPlayNext = {
            if (track.isPlayable()) {
                vm.player.playNext(track)
                vm.showMessage("Играет следующим: ${track.title}")
            } else {
                vm.showMessage(nonPlayableReason(track))
            }
        },
        onAddToQueue = {
            if (track.isPlayable()) {
                vm.player.addToQueue(track)
                vm.showMessage("Добавлено в очередь: ${track.title}")
            } else {
                vm.showMessage(nonPlayableReason(track))
            }
        },
        onAddToPlaylist = { onAddToPlaylist(track) },
        onOpenExternal = track.externalUrl?.takeIf { it.isNotBlank() }?.let { url -> { vm.openUrl(url) } },
        onRemoveFromPlaylist = onRemoveFromPlaylist?.let { cb -> { cb(track) } },
        onDeleteLocal = if (track.provider == "local") {
            { vm.removeLocal(track) }
        } else {
            null
        },
    )
}

/** Кнопка-строка для перехода в раздел или действие. */
@Composable
fun ActionRow(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    title: String,
    subtitle: String? = null,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color? = null,
    enabled: Boolean = true,
    trailing: (@Composable () -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    val fg = if (enabled) (tint ?: palette.text) else palette.text3
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(36.dp)
                .clip(RoundedCornerShape(11.dp))
                .background(palette.surface2),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                icon,
                contentDescription = null,
                tint = if (enabled) (tint ?: palette.accent) else palette.text3,
                modifier = Modifier.size(19.dp),
            )
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(title, color = fg, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (subtitle != null) {
                Spacer(Modifier.height(1.dp))
                Text(subtitle, color = palette.text2, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
        }
        if (trailing != null) {
            Spacer(Modifier.width(8.dp))
            trailing()
        }
    }
}

@Composable
fun StatTile(
    value: String,
    label: String,
    modifier: Modifier = Modifier,
) {
    val palette = LocalTishoraPalette.current
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(16.dp))
            .background(palette.surface)
            .padding(horizontal = 10.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Text(value, color = palette.text, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
        Text(label, color = palette.text2, style = MaterialTheme.typography.labelSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
