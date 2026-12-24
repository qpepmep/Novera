package com.qpepmep.tishora.ui

import android.net.Uri
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.PlaylistPlay
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.R
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.isPlayable
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager
import java.io.File

/** Мягкие световые пятна на фоне — как в десктопной Tishora. */
@Composable
fun GlowBackdrop(
    modifier: Modifier = Modifier,
    primary: Color? = null,
    secondary: Color? = null,
    topFraction: Float = 0.18f,
    bottomFraction: Float = 1.0f,
) {
    val palette = LocalTishoraPalette.current
    val c1 = primary ?: palette.accent
    val c2 = secondary ?: palette.accent2
    Canvas(modifier) {
        if (size.width <= 0f || size.height <= 0f) return@Canvas
        val r1 = size.width * 0.95f
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(c1.copy(alpha = if (palette.dark) 0.20f else 0.14f), Color.Transparent),
                center = Offset(size.width * 0.92f, size.height * topFraction),
                radius = r1,
            ),
            radius = r1,
            center = Offset(size.width * 0.92f, size.height * topFraction),
        )
        val r2 = size.width * 0.85f
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(c2.copy(alpha = if (palette.dark) 0.12f else 0.10f), Color.Transparent),
                center = Offset(size.width * 0.02f, size.height * bottomFraction),
                radius = r2,
            ),
            radius = r2,
            center = Offset(size.width * 0.02f, size.height * bottomFraction),
        )
    }
}

@Composable
fun Panel(
    modifier: Modifier = Modifier,
    color: Color = LocalTishoraPalette.current.surface,
    borderColor: Color = LocalTishoraPalette.current.border,
    corner: Dp = 20.dp,
    contentPadding: PaddingValues = PaddingValues(16.dp),
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val shape = RoundedCornerShape(corner)
    var base = modifier.clip(shape).background(color).border(1.dp, borderColor, shape)
    if (onClick != null) base = base.clickable(onClick = onClick)
    Column(modifier = base.padding(contentPadding), content = content)
}

@Composable
fun PrimaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    loading: Boolean = false,
    icon: ImageVector? = null,
    compact: Boolean = false,
) {
    val palette = LocalTishoraPalette.current
    val active = enabled && !loading
    val bg = if (active) palette.accent else palette.surface3
    val fg = if (active) palette.onAccent else palette.text3
    val shape = RoundedCornerShape(if (compact) 12.dp else 14.dp)
    Row(
        modifier = modifier
            .height(if (compact) 40.dp else 48.dp)
            .clip(shape)
            .background(bg)
            .clickable(enabled = active, onClick = onClick)
            .padding(horizontal = if (compact) 14.dp else 18.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (loading) {
            CircularProgressIndicator(modifier = Modifier.size(18.dp), color = fg, strokeWidth = 2.dp)
            Spacer(Modifier.width(8.dp))
        } else if (icon != null) {
            Icon(icon, contentDescription = null, tint = fg, modifier = Modifier.size(if (compact) 18.dp else 20.dp))
            Spacer(Modifier.width(7.dp))
        }
        Text(
            text = text,
            color = fg,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
fun SecondaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    loading: Boolean = false,
    icon: ImageVector? = null,
    tint: Color? = null,
    compact: Boolean = false,
) {
    val palette = LocalTishoraPalette.current
    val fg = when {
        !enabled -> palette.text3
        tint != null -> tint
        else -> palette.text
    }
    val shape = RoundedCornerShape(if (compact) 12.dp else 14.dp)
    Row(
        modifier = modifier
            .height(if (compact) 40.dp else 46.dp)
            .clip(shape)
            .background(palette.surface2)
            .border(1.dp, palette.border, shape)
            .clickable(enabled = enabled && !loading, onClick = onClick)
            .padding(horizontal = if (compact) 12.dp else 16.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (loading) {
            CircularProgressIndicator(modifier = Modifier.size(17.dp), color = palette.accent, strokeWidth = 2.dp)
            Spacer(Modifier.width(7.dp))
        } else if (icon != null) {
            Icon(icon, contentDescription = null, tint = fg, modifier = Modifier.size(if (compact) 17.dp else 19.dp))
            Spacer(Modifier.width(6.dp))
        }
        Text(
            text = text,
            color = fg,
            style = MaterialTheme.typography.labelLarge,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
fun CircleIconButton(
    icon: ImageVector,
    contentDescription: String?,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color? = null,
    background: Color? = null,
    bordered: Boolean = false,
    enabled: Boolean = true,
    iconSize: Dp = 22.dp,
) {
    val palette = LocalTishoraPalette.current
    val fg = when {
        !enabled -> palette.text3.copy(alpha = 0.6f)
        tint != null -> tint
        else -> palette.text
    }
    var base = modifier
        .size(44.dp)
        .clip(CircleShape)
        .background(background ?: Color.Transparent)
    if (bordered) base = base.border(1.dp, palette.border, CircleShape)
    Box(
        modifier = base.clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = contentDescription, tint = fg, modifier = Modifier.size(iconSize))
    }
}

@Composable
fun TishoraChip(
    text: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    leadingIcon: ImageVector? = null,
    enabled: Boolean = true,
) {
    val palette = LocalTishoraPalette.current
    val bg = if (selected) palette.accent.copy(alpha = if (palette.dark) 0.18f else 0.12f) else palette.surface2
    val border = if (selected) palette.accent.copy(alpha = 0.6f) else palette.border
    val fg = when {
        !enabled -> palette.text3
        selected -> palette.accent
        else -> palette.text2
    }
    val shape = RoundedCornerShape(50)
    Row(
        modifier = modifier
            .height(36.dp)
            .clip(shape)
            .background(bg)
            .border(1.dp, border, shape)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leadingIcon != null) {
            Icon(leadingIcon, contentDescription = null, tint = fg, modifier = Modifier.size(15.dp))
            Spacer(Modifier.width(5.dp))
        }
        Text(text, color = fg, style = MaterialTheme.typography.labelMedium, maxLines = 1)
    }
}

@Composable
fun SectionLabel(text: String, modifier: Modifier = Modifier) {
    val palette = LocalTishoraPalette.current
    Text(
        text = text.uppercase(),
        modifier = modifier,
        color = palette.text3,
        style = MaterialTheme.typography.labelSmall,
        fontWeight = FontWeight.SemiBold,
        letterSpacing = 1.1.sp,
    )
}

@Composable
fun CoverArt(
    cover: String?,
    title: String,
    modifier: Modifier = Modifier,
    corner: Dp = 12.dp,
    fallbackIcon: ImageVector = Icons.Rounded.MusicNote,
) {
    val palette = LocalTishoraPalette.current
    val shape = RoundedCornerShape(corner)
    BoxWithConstraints(
        modifier = modifier
            .clip(shape)
            .background(Brush.linearGradient(listOf(palette.surface3, palette.surface2))),
        contentAlignment = Alignment.Center,
    ) {
        val iconSize = minOf(maxWidth, maxHeight) * 0.36f
        Icon(
            fallbackIcon,
            contentDescription = null,
            tint = palette.text3.copy(alpha = 0.65f),
            modifier = Modifier.size(iconSize),
        )
        if (!cover.isNullOrBlank()) {
            val context = LocalContext.current
            val model: Any = if (cover.startsWith("file://")) {
                try {
                    Uri.parse(cover).path?.let { File(it) } ?: cover
                } catch (_: Exception) {
                    cover
                }
            } else {
                cover
            }
            AsyncImage(
                model = ImageRequest.Builder(context).data(model).crossfade(180).build(),
                contentDescription = title,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        }
    }
}

@Composable
fun ProviderLogo(provider: String, size: Dp = 40.dp, modifier: Modifier = Modifier) {
    val palette = LocalTishoraPalette.current
    val drawable = when (provider) {
        "yandex" -> R.drawable.logo_yandex
        "vk" -> R.drawable.logo_vk
        "spotify" -> R.drawable.logo_spotify
        else -> 0
    }
    if (drawable != 0) {
        Image(
            painter = painterResource(drawable),
            contentDescription = ProviderMeta.label(provider),
            modifier = modifier
                .size(size)
                .clip(RoundedCornerShape(size * 0.26f)),
        )
    } else {
        val icon = when (provider) {
            "local" -> Icons.Rounded.FolderOpen
            "user" -> Icons.Rounded.PlaylistPlay
            else -> Icons.Rounded.MusicNote
        }
        Box(
            modifier = modifier
                .size(size)
                .clip(RoundedCornerShape(size * 0.26f))
                .background(palette.accent.copy(alpha = 0.15f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = ProviderMeta.label(provider), tint = palette.accent, modifier = Modifier.size(size * 0.54f))
        }
    }
}

@Composable
fun ErrorBanner(
    message: String,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    onDismiss: (() -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(palette.surface2)
            .border(1.dp, MaterialTheme.colorScheme.error.copy(alpha = 0.35f), RoundedCornerShape(14.dp))
            .padding(start = 12.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Icon(
            Icons.Rounded.ErrorOutline,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.error,
            modifier = Modifier
                .padding(top = 1.dp)
                .size(18.dp),
        )
        Spacer(Modifier.width(9.dp))
        Column(Modifier.weight(1f)) {
            Text(message, color = palette.text, style = MaterialTheme.typography.bodySmall)
            if (actionLabel != null && onAction != null) {
                Spacer(Modifier.height(4.dp))
                Text(
                    actionLabel,
                    color = palette.accent,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(onClick = onAction)
                        .padding(vertical = 3.dp, horizontal = 2.dp),
                )
            }
        }
        if (onDismiss != null) {
            IconButton(onClick = onDismiss, modifier = Modifier.size(28.dp)) {
                Icon(Icons.Rounded.Close, contentDescription = "Скрыть", tint = palette.text3, modifier = Modifier.size(17.dp))
            }
        }
    }
}

@Composable
fun NoticeBanner(text: String, modifier: Modifier = Modifier) {
    val palette = LocalTishoraPalette.current
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(palette.surface2)
            .border(1.dp, palette.border, RoundedCornerShape(14.dp))
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Icon(Icons.Rounded.Info, contentDescription = null, tint = palette.accent2, modifier = Modifier.size(18.dp))
        Spacer(Modifier.width(9.dp))
        Text(text, color = palette.text2, style = MaterialTheme.typography.bodySmall, modifier = Modifier.weight(1f))
    }
}

@Composable
fun EmptyHint(
    icon: ImageVector,
    title: String,
    text: String,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 30.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .size(64.dp)
                .clip(CircleShape)
                .background(palette.surface2)
                .border(1.dp, palette.border, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, tint = palette.accent, modifier = Modifier.size(28.dp))
        }
        Spacer(Modifier.height(14.dp))
        Text(title, color = palette.text, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        Spacer(Modifier.height(6.dp))
        Text(text, color = palette.text2, style = MaterialTheme.typography.bodySmall, textAlign = TextAlign.Center)
        if (actionLabel != null && onAction != null) {
            Spacer(Modifier.height(14.dp))
            SecondaryButton(text = actionLabel, onClick = onAction, icon = Icons.Rounded.Add, compact = true)
        }
    }
}

@Composable
private fun RowScopeMenuAction(
    label: String,
    icon: ImageVector,
    color: Color,
    onClick: () -> Unit,
) {
    DropdownMenuItem(
        text = { Text(label, color = color, style = MaterialTheme.typography.bodyMedium) },
        onClick = onClick,
        leadingIcon = { Icon(icon, contentDescription = null, tint = color, modifier = Modifier.size(19.dp)) },
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
    )
}

@Composable
fun TrackRow(
    track: Track,
    modifier: Modifier = Modifier,
    index: Int? = null,
    isCurrent: Boolean = false,
    isPlaying: Boolean = false,
    isLiked: Boolean = false,
    showProvider: Boolean = false,
    onClick: () -> Unit,
    onLike: (() -> Unit)? = null,
    onPlayNext: (() -> Unit)? = null,
    onAddToQueue: (() -> Unit)? = null,
    onAddToPlaylist: (() -> Unit)? = null,
    onOpenExternal: (() -> Unit)? = null,
    onRemoveFromPlaylist: (() -> Unit)? = null,
    onDeleteLocal: (() -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    val context = LocalContext.current
    var menuOpen by remember { mutableStateOf(false) }
    val rowBg = if (isCurrent) palette.accent.copy(alpha = if (palette.dark) 0.09f else 0.08f) else Color.Transparent
    val shape = RoundedCornerShape(14.dp)
    val hasMenu = onPlayNext != null || onAddToQueue != null || onAddToPlaylist != null || onLike != null ||
        onOpenExternal != null || onRemoveFromPlaylist != null || onDeleteLocal != null
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(rowBg)
            .clickable(onClick = onClick)
            .padding(start = 6.dp, end = 2.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (index != null) {
            Box(Modifier.width(26.dp), contentAlignment = Alignment.Center) {
                if (isCurrent && isPlaying) {
                    Icon(Icons.Rounded.GraphicEq, contentDescription = "Играет", tint = palette.accent, modifier = Modifier.size(18.dp))
                } else {
                    Text(
                        text = index.toString().padStart(2, '0'),
                        color = if (isCurrent) palette.accent else palette.text3,
                        style = MaterialTheme.typography.labelMedium,
                    )
                }
            }
            Spacer(Modifier.width(2.dp))
        }
        CoverArt(cover = track.cover, title = track.title, modifier = Modifier.size(48.dp), corner = 11.dp)
        Spacer(Modifier.width(11.dp))
        Column(Modifier.weight(1f)) {
            Text(
                text = track.title,
                color = if (isCurrent) palette.accent else palette.text,
                style = MaterialTheme.typography.bodyLarge,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.height(1.dp))
            val subtitle = buildString {
                if (isCurrent && isPlaying) append("Играет · ")
                if (showProvider) append(ProviderMeta.shortLabel(track.provider)).append(" · ")
                append(track.artist.ifBlank { "Неизвестный исполнитель" })
            }
            Text(
                text = subtitle,
                color = if (isCurrent && isPlaying) palette.accent.copy(alpha = 0.9f) else palette.text2,
                style = MaterialTheme.typography.bodySmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (!track.isPlayable()) {
            Text(
                text = if (track.provider == "spotify") "нет превью" else "недоступно",
                color = palette.text3,
                style = MaterialTheme.typography.labelSmall,
                modifier = Modifier.padding(horizontal = 4.dp),
                maxLines = 1,
            )
        } else if (track.duration > 0.0) {
            Text(
                text = PlayerManager.formatDuration(track.duration),
                color = palette.text3,
                style = MaterialTheme.typography.labelSmall,
                modifier = Modifier.padding(horizontal = 4.dp),
                maxLines = 1,
            )
        }
        if (onLike != null) {
            IconButton(onClick = onLike, modifier = Modifier.size(34.dp)) {
                Icon(
                    imageVector = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                    contentDescription = if (isLiked) "Убрать из избранного" else "Мне нравится",
                    tint = if (isLiked) palette.accent else palette.text3,
                    modifier = Modifier.size(19.dp),
                )
            }
        }
        if (hasMenu) {
            Box {
                IconButton(onClick = { menuOpen = true }, modifier = Modifier.size(32.dp)) {
                    Icon(Icons.Rounded.MoreVert, contentDescription = "Ещё", tint = palette.text3, modifier = Modifier.size(19.dp))
                }
                DropdownMenu(
                    expanded = menuOpen,
                    onDismissRequest = { menuOpen = false },
                    modifier = Modifier.background(palette.surface2),
                ) {
                    if (onPlayNext != null) {
                        RowScopeMenuAction("Играть следующим", Icons.Rounded.PlayArrow, palette.text) {
                            menuOpen = false
                            onPlayNext()
                        }
                    }
                    if (onAddToQueue != null) {
                        RowScopeMenuAction("В очередь", Icons.Rounded.QueueMusic, palette.text) {
                            menuOpen = false
                            onAddToQueue()
                        }
                    }
                    if (onAddToPlaylist != null) {
                        RowScopeMenuAction("Добавить в плейлист", Icons.Rounded.PlaylistAdd, palette.text) {
                            menuOpen = false
                            onAddToPlaylist()
                        }
                    }
                    if (onLike != null) {
                        RowScopeMenuAction(
                            if (isLiked) "Убрать из избранного" else "Мне нравится",
                            if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            palette.text,
                        ) {
                            menuOpen = false
                            onLike()
                        }
                    }
                    if (onOpenExternal != null) {
                        RowScopeMenuAction("Открыть в сервисе", Icons.Rounded.OpenInNew, palette.text) {
                            menuOpen = false
                            onOpenExternal()
                        }
                    }
                    if (onRemoveFromPlaylist != null) {
                        RowScopeMenuAction("Убрать из плейлиста", Icons.Rounded.Delete, MaterialTheme.colorScheme.error) {
                            menuOpen = false
                            onRemoveFromPlaylist()
                        }
                    }
                    if (onDeleteLocal != null) {
                        RowScopeMenuAction("Удалить с устройства", Icons.Rounded.Delete, MaterialTheme.colorScheme.error) {
                            menuOpen = false
                            onDeleteLocal()
                        }
                    }
                }
            }
        } else {
            Spacer(Modifier.width(4.dp))
        }
    }
}

@Composable
fun LocalImportBanner(vm: AppViewModel, modifier: Modifier = Modifier) {
    val palette = LocalTishoraPalette.current
    val state by vm.localImport.collectAsStateWithLifecycle()
    if (state.running) {
        Panel(modifier = modifier.fillMaxWidth(), color = palette.surface2, corner = 16.dp, contentPadding = PaddingValues(14.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(modifier = Modifier.size(18.dp), color = palette.accent, strokeWidth = 2.dp)
                Spacer(Modifier.width(10.dp))
                Text("Импортируем файлы (${state.total})…", color = palette.text, style = MaterialTheme.typography.bodyMedium)
            }
            Spacer(Modifier.height(10.dp))
            LinearProgressIndicator(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(4.dp)
                    .clip(RoundedCornerShape(50)),
                color = palette.accent,
                trackColor = palette.track,
            )
        }
    } else if (state.added > 0 || state.failures.isNotEmpty()) {
        Panel(modifier = modifier.fillMaxWidth(), color = palette.surface2, corner = 16.dp, contentPadding = PaddingValues(12.dp)) {
            Row(verticalAlignment = Alignment.Top) {
                Column(Modifier.weight(1f)) {
                    val summary = buildString {
                        if (state.added > 0) append("Добавлено: ${state.added}")
                        if (state.added > 0 && state.failures.isNotEmpty()) append(" · ")
                        if (state.failures.isNotEmpty()) append("Не удалось: ${state.failures.size}")
                    }
                    Text(summary, color = palette.text, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                    if (state.failures.isNotEmpty()) {
                        Spacer(Modifier.height(4.dp))
                        Text(
                            state.failures.take(4).joinToString("\n"),
                            color = palette.text2,
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
                IconButton(onClick = { vm.dismissLocalImport() }, modifier = Modifier.size(28.dp)) {
                    Icon(Icons.Rounded.Close, contentDescription = "Скрыть", tint = palette.text3, modifier = Modifier.size(17.dp))
                }
            }
        }
    }
}

@Composable
fun MiniPlayer(vm: AppViewModel, playback: PlaybackUiState, onOpen: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val track = playback.currentTrack ?: return
    val progress = if (playback.durationMs > 0L) {
        (playback.positionMs.toFloat() / playback.durationMs.toFloat()).coerceIn(0f, 1f)
    } else {
        0f
    }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(palette.surface)
            .clickable(onClick = onOpen),
    ) {
        HorizontalDivider(color = palette.border, thickness = 1.dp)
        Box(
            Modifier
                .fillMaxWidth()
                .height(2.dp)
                .background(palette.track),
        ) {
            Box(
                Modifier
                    .fillMaxWidth(progress)
                    .height(2.dp)
                    .background(palette.accent),
            )
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 12.dp, end = 6.dp, top = 8.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CoverArt(cover = track.cover, title = track.title, modifier = Modifier.size(44.dp), corner = 10.dp)
            Spacer(Modifier.width(10.dp))
            Column(Modifier.weight(1f)) {
                Text(
                    text = track.title,
                    color = if (playback.error != null) MaterialTheme.colorScheme.error else palette.text,
                    style = MaterialTheme.typography.titleSmall,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = when {
                        playback.error != null -> "Ошибка воспроизведения — открыть плеер"
                        playback.isBuffering && !playback.isPlaying -> "Загрузка потока…"
                        playback.preview -> "Предпросмотр · ${track.artist}"
                        else -> track.artist
                    },
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            IconButton(onClick = { vm.player.previous() }, modifier = Modifier.size(38.dp)) {
                Icon(Icons.Rounded.SkipPrevious, contentDescription = "Предыдущий трек", tint = palette.text2, modifier = Modifier.size(25.dp))
            }
            Box(
                modifier = Modifier
                    .size(42.dp)
                    .clip(CircleShape)
                    .background(palette.accent)
                    .clickable { vm.player.togglePlayPause() },
                contentAlignment = Alignment.Center,
            ) {
                if (playback.isBuffering && !playback.isPlaying) {
                    CircularProgressIndicator(modifier = Modifier.size(19.dp), color = palette.onAccent, strokeWidth = 2.dp)
                } else {
                    Icon(
                        imageVector = if (playback.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = if (playback.isPlaying) "Пауза" else "Играть",
                        tint = palette.onAccent,
                        modifier = Modifier.size(26.dp),
                    )
                }
            }
            IconButton(onClick = { vm.player.next() }, modifier = Modifier.size(38.dp)) {
                Icon(Icons.Rounded.SkipNext, contentDescription = "Следующий трек", tint = palette.text2, modifier = Modifier.size(25.dp))
            }
        }
    }
}
