package com.qpepmep.tishora.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistPlay
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.allPlaylists
import com.qpepmep.tishora.data.findPlaylist
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.data.likedTracks
import com.qpepmep.tishora.data.playlistTracks
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager

@Composable
fun LibraryScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    tab: String,
    onTabChange: (String) -> Unit,
    onNavigate: (String) -> Unit,
    onCreatePlaylist: () -> Unit,
    onImportLocal: () -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val playlists = store.allPlaylists()
    val liked = store.likedTracks()
    val history = store.state.history.asSequence().mapNotNull { store.findTrack(it) }.distinctBy { it.id }.toList()
    val local = store.local
    val tabs = listOf(
        Triple("playlists", "Плейлисты", playlists.size),
        Triple("liked", "Любимое", liked.size),
        Triple("history", "История", history.size),
        Triple("local", "Локальные", local.size),
    )

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 18.dp, end = 10.dp, top = 12.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text("Медиатека", color = palette.text, style = MaterialTheme.typography.headlineMedium)
                Spacer(Modifier.height(2.dp))
                Text(
                    "${pluralTracks(liked.size)} в избранном · ${pluralPlaylists(playlists.size)} · ${store.local.size} локальных",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            CircleIconButton(
                icon = if (tab == "local") Icons.Rounded.FolderOpen else Icons.Rounded.Add,
                contentDescription = if (tab == "local") "Добавить файлы" else "Новый плейлист",
                onClick = { if (tab == "local") onImportLocal() else onCreatePlaylist() },
                background = palette.surface2,
                bordered = true,
            )
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 14.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            for ((id, label, count) in tabs) {
                TishoraChip(
                    text = "$label · $count",
                    selected = tab == id,
                    onClick = { onTabChange(id) },
                )
            }
        }

        Box(modifier = Modifier.weight(1f)) {
            when (tab) {
                "liked" -> LikedTab(vm, store, playback, liked, onAddToPlaylist, onNavigate)
                "history" -> HistoryTab(vm, store, playback, history, onAddToPlaylist, onNavigate)
                "local" -> LocalTab(vm, store, playback, local, onImportLocal, onAddToPlaylist)
                else -> PlaylistsTab(vm, store, playlists, onNavigate, onCreatePlaylist, onImportLocal)
            }
        }
    }
}

// ------------------------------------------------------------------ Плейлисты

@Composable
private fun PlaylistsTab(
    vm: AppViewModel,
    store: Store,
    playlists: List<Playlist>,
    onNavigate: (String) -> Unit,
    onCreatePlaylist: () -> Unit,
    onImportLocal: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    var pendingDelete by remember { mutableStateOf<Playlist?>(null) }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            PrimaryButton(
                text = "Новый плейлист",
                onClick = onCreatePlaylist,
                icon = Icons.Rounded.Add,
                modifier = Modifier.weight(1f),
                compact = true,
            )
            SecondaryButton(
                text = "Файлы",
                onClick = onImportLocal,
                icon = Icons.Rounded.FolderOpen,
                compact = true,
            )
        }
        LocalImportBanner(vm, modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp))

        if (playlists.isEmpty()) {
            EmptyHint(
                icon = Icons.Rounded.PlaylistPlay,
                title = "Плейлистов пока нет",
                text = "Создайте свой плейлист или подключите сервис — плейлисты из Яндекс Музыки, VK и Spotify появятся здесь после синхронизации.",
                actionLabel = "Создать плейлист",
                onAction = onCreatePlaylist,
            )
        } else {
            LazyVerticalGrid(
                columns = GridCells.Fixed(2),
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(start = 14.dp, end = 14.dp, top = 6.dp, bottom = 20.dp),
                horizontalArrangement = Arrangement.spacedBy(11.dp),
                verticalArrangement = Arrangement.spacedBy(11.dp),
            ) {
                items(playlists, key = { it.id }) { pl ->
                    PlaylistCard(
                        playlist = pl,
                        onOpen = {
                            if (pl.id == "local:pl:local") onNavigate("local") else onNavigate("playlist:${pl.id}")
                        },
                        onDelete = if (pl.provider == "user") ({ pendingDelete = pl }) else null,
                    )
                }
            }
        }
    }

    pendingDelete?.let { pl ->
        ConfirmDialog(
            title = "Удалить плейлист?",
            text = "«${pl.title}» и список треков в нём будут удалены. Сами треки останутся в библиотеке.",
            confirmLabel = "Удалить",
            danger = true,
            onConfirm = {
                vm.deletePlaylist(pl.id)
                pendingDelete = null
            },
            onDismiss = { pendingDelete = null },
        )
    }
}

@Composable
private fun PlaylistCard(
    playlist: Playlist,
    onOpen: () -> Unit,
    onDelete: (() -> Unit)?,
) {
    val palette = LocalTishoraPalette.current
    var menu by remember { mutableStateOf(false) }
    val count = when (playlist.id) {
        "local:pl:local" -> playlist.trackIds.size
        else -> playlist.trackIds.size.takeIf { it > 0 } ?: playlist.count?.toInt() ?: 0
    }
    Column(
        modifier = Modifier
            .clip(RoundedCornerShape(18.dp))
            .background(palette.surface)
            .border(1.dp, palette.border, RoundedCornerShape(18.dp))
            .clickable(onClick = onOpen)
            .padding(8.dp),
    ) {
        Box {
            CoverArt(
                cover = playlist.cover,
                title = playlist.title,
                modifier = Modifier
                    .fillMaxWidth()
                    .aspectRatio(1f),
                corner = 13.dp,
                fallbackIcon = if (playlist.provider == "user") Icons.Rounded.PlaylistPlay else Icons.Rounded.MusicNote,
            )
            Box(modifier = Modifier.align(Alignment.BottomStart).padding(6.dp)) {
                ProviderLogo(playlist.provider, size = 24.dp)
            }
            if (onDelete != null) {
                Box(modifier = Modifier.align(Alignment.TopEnd).padding(2.dp)) {
                    Box(
                        modifier = Modifier
                            .size(30.dp)
                            .clip(CircleShape)
                            .background(Color.Black.copy(alpha = 0.45f))
                            .clickable { menu = true },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.MoreVert, contentDescription = "Ещё", tint = Color.White, modifier = Modifier.size(18.dp))
                    }
                    DropdownMenu(
                        expanded = menu,
                        onDismissRequest = { menu = false },
                        modifier = Modifier.background(palette.surface2),
                    ) {
                        DropdownMenuItem(
                            text = { Text("Удалить плейлист", color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodyMedium) },
                            onClick = {
                                menu = false
                                onDelete()
                            },
                            leadingIcon = {
                                Icon(Icons.Rounded.Delete, contentDescription = null, tint = MaterialTheme.colorScheme.error, modifier = Modifier.size(19.dp))
                            },
                        )
                    }
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        Text(
            text = playlist.title.ifBlank { "Плейлист" },
            color = palette.text,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = FontWeight.SemiBold,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(horizontal = 2.dp),
        )
        Spacer(Modifier.height(2.dp))
        Text(
            text = "${pluralTracks(count)} · ${ProviderMeta.shortLabel(playlist.provider)}",
            color = palette.text2,
            style = MaterialTheme.typography.labelSmall,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(horizontal = 2.dp),
        )
        Spacer(Modifier.height(2.dp))
    }
}

// ------------------------------------------------------------------ Любимое

@Composable
private fun LikedTab(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    liked: List<Track>,
    onAddToPlaylist: (Track) -> Unit,
    onNavigate: (String) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    if (liked.isEmpty()) {
        EmptyHint(
            icon = Icons.Rounded.MusicNote,
            title = "В избранном пока пусто",
            text = "Нажимайте сердечко у треков в волне, поиске и плейлистах — они соберутся здесь и будут учитываться в «Моей волне».",
            actionLabel = "Перейти к поиску",
            onAction = { onNavigate("search") },
        )
        return
    }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 18.dp),
    ) {
        item(key = "head") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 14.dp, end = 14.dp, top = 4.dp, bottom = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PrimaryButton(
                    text = "Слушать всё",
                    onClick = { vm.player.play(liked) },
                    icon = Icons.Rounded.PlayArrow,
                    modifier = Modifier.weight(1f),
                    compact = true,
                )
                SecondaryButton(
                    text = "Перемешать",
                    onClick = {
                        if (!vm.player.state.value.shuffle) vm.player.toggleShuffle()
                        vm.player.play(liked, liked.randomOrNull()?.id)
                    },
                    icon = Icons.Rounded.Shuffle,
                    compact = true,
                )
            }
        }
        itemsIndexed(liked, key = { _, t -> t.id }) { idx, track ->
            PlayableTrackItem(
                track = track,
                contextTracks = liked,
                store = store,
                playback = playback,
                vm = vm,
                index = idx + 1,
                showProvider = true,
                onAddToPlaylist = onAddToPlaylist,
                modifier = Modifier.padding(horizontal = 8.dp),
            )
        }
    }
}

// ------------------------------------------------------------------ История

@Composable
private fun HistoryTab(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    history: List<Track>,
    onAddToPlaylist: (Track) -> Unit,
    onNavigate: (String) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    var confirmClear by remember { mutableStateOf(false) }
    if (history.isEmpty()) {
        EmptyHint(
            icon = Icons.Rounded.History,
            title = "История пуста",
            text = "Включите волну или плейлист — недавно прослушанные треки появятся здесь.",
            actionLabel = "На главную",
            onAction = { onNavigate("home") },
        )
        return
    }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 18.dp),
    ) {
        item(key = "head") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 14.dp, end = 14.dp, top = 4.dp, bottom = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PrimaryButton(
                    text = "Слушать всё",
                    onClick = { vm.player.play(history) },
                    icon = Icons.Rounded.PlayArrow,
                    modifier = Modifier.weight(1f),
                    compact = true,
                )
                SecondaryButton(
                    text = "Очистить",
                    onClick = { confirmClear = true },
                    icon = Icons.Rounded.Delete,
                    tint = MaterialTheme.colorScheme.error,
                    compact = true,
                )
            }
        }
        itemsIndexed(history, key = { _, t -> t.id }) { idx, track ->
            PlayableTrackItem(
                track = track,
                contextTracks = history,
                store = store,
                playback = playback,
                vm = vm,
                index = idx + 1,
                showProvider = true,
                onAddToPlaylist = onAddToPlaylist,
                modifier = Modifier.padding(horizontal = 8.dp),
            )
        }
    }
    if (confirmClear) {
        ConfirmDialog(
            title = "Очистить историю?",
            text = "Список недавно прослушанных треков будет очищен. Лайки и плейлисты останутся на месте.",
            confirmLabel = "Очистить",
            danger = true,
            onConfirm = {
                vm.clearHistory()
                confirmClear = false
            },
            onDismiss = { confirmClear = false },
        )
    }
}

// ------------------------------------------------------------------ Локальные файлы

@Composable
private fun LocalTab(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    local: List<Track>,
    onImportLocal: () -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val importState by vm.localImport.collectAsStateWithLifecycle()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 18.dp),
    ) {
        item(key = "head") {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp, vertical = 4.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    PrimaryButton(
                        text = if (importState.running) "Импортируем…" else "Добавить файлы",
                        onClick = onImportLocal,
                        icon = Icons.Rounded.FolderOpen,
                        modifier = Modifier.weight(1f),
                        enabled = !importState.running,
                        loading = importState.running,
                        compact = true,
                    )
                    if (local.isNotEmpty()) {
                        SecondaryButton(
                            text = "Слушать всё",
                            onClick = { vm.player.play(local) },
                            icon = Icons.Rounded.PlayArrow,
                            compact = true,
                        )
                    }
                }
                LocalImportBanner(vm)
                Text(
                    "MP3, FLAC, WAV, OGG, M4A и AAC. Файлы копируются в приватную папку приложения на этом устройстве и никуда не загружаются.",
                    color = palette.text3,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
        if (local.isEmpty()) {
            item(key = "empty") {
                EmptyHint(
                    icon = Icons.Rounded.FolderOpen,
                    title = "Локальных файлов нет",
                    text = "Добавьте музыку с устройства — Tishora прочитает названия, исполнителей и обложки и включит треки в «Мою волну».",
                    actionLabel = if (importState.running) null else "Выбрать файлы",
                    onAction = if (importState.running) null else onImportLocal,
                )
            }
        } else {
            itemsIndexed(local, key = { _, t -> t.id }) { idx, track ->
                PlayableTrackItem(
                    track = track,
                    contextTracks = local,
                    store = store,
                    playback = playback,
                    vm = vm,
                    index = idx + 1,
                    showProvider = false,
                    onAddToPlaylist = onAddToPlaylist,
                    modifier = Modifier.padding(horizontal = 8.dp),
                )
            }
        }
    }
}

// ------------------------------------------------------------------ Экран плейлиста

@Composable
fun PlaylistDetailScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    playlistId: String,
    onBack: () -> Unit,
    onNavigate: (String) -> Unit,
    onImportLocal: () -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val playlist = store.findPlaylist(playlistId)
    if (playlist == null) {
        Column(modifier = Modifier.fillMaxSize()) {
            PageHeader(title = "Плейлист", onBack = onBack)
            EmptyHint(
                icon = Icons.Rounded.PlaylistPlay,
                title = "Плейлист не найден",
                text = "Возможно, он был удалён или сервис отключён. Вернитесь в медиатеку и выберите другой плейлист.",
                actionLabel = "В медиатеку",
                onAction = onBack,
            )
        }
        return
    }

    val tracks = store.playlistTracks(playlist)
    val totalSeconds = tracks.sumOf { if (it.duration > 0.0) it.duration else 0.0 }
    val totalLabel = if (totalSeconds > 0.0) PlayerManager.formatTime((totalSeconds * 1000).toLong()) else ""
    var confirmDelete by remember { mutableStateOf(false) }
    val isLocal = playlist.id == "local:pl:local"
    val isCustom = playlist.provider == "user"

    Column(modifier = Modifier.fillMaxSize()) {
        PageHeader(
            title = playlist.title.ifBlank { "Плейлист" },
            eyebrow = ProviderMeta.label(playlist.provider),
            subtitle = buildString {
                append(pluralTracks(if (tracks.isNotEmpty()) tracks.size else playlist.trackIds.size))
                if (totalLabel.isNotEmpty()) append(" · $totalLabel")
                if (playlist.description.isNotBlank()) append(" · ${playlist.description}")
            },
            onBack = onBack,
            trailing = {
                if (isCustom) {
                    CircleIconButton(
                        icon = Icons.Rounded.Delete,
                        contentDescription = "Удалить плейлист",
                        onClick = { confirmDelete = true },
                        background = palette.surface2,
                        bordered = true,
                        tint = MaterialTheme.colorScheme.error,
                        iconSize = 20.dp,
                    )
                } else if (!playlist.externalUrl.isNullOrBlank()) {
                    CircleIconButton(
                        icon = Icons.Rounded.OpenInNew,
                        contentDescription = "Открыть в сервисе",
                        onClick = { vm.openUrl(playlist.externalUrl) },
                        background = palette.surface2,
                        bordered = true,
                        iconSize = 20.dp,
                    )
                }
            },
        )

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(bottom = 20.dp),
        ) {
            item(key = "hero") {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverArt(
                        cover = playlist.cover,
                        title = playlist.title,
                        modifier = Modifier.size(104.dp),
                        corner = 20.dp,
                        fallbackIcon = if (isCustom) Icons.Rounded.PlaylistPlay else Icons.Rounded.MusicNote,
                    )
                    Spacer(Modifier.width(14.dp))
                    val playingFromThis = playback.isPlaying && playback.currentTrack != null &&
                        tracks.any { it.id == playback.currentTrack?.id } &&
                        playback.queue.map { it.id }.containsAll(tracks.map { it.id })
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            GlowPlayButton(
                                playing = playingFromThis,
                                loading = false,
                                onClick = {
                                    val current = playback.currentTrack
                                    val inPlaylist = current != null && tracks.any { it.id == current.id }
                                    if (inPlaylist && playback.isPlaying) vm.player.pause()
                                    else if (tracks.isNotEmpty()) {
                                        val startId = current?.takeIf { t -> tracks.any { it.id == t.id } }?.id
                                        vm.player.play(tracks, startId)
                                    }
                                },
                                size = 52.dp,
                                enabled = tracks.isNotEmpty(),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(
                                    text = when {
                                        playingFromThis -> "Играет"
                                        tracks.isEmpty() -> "Пусто"
                                        else -> "Слушать"
                                    },
                                    color = palette.text,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.SemiBold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = pluralTracks(tracks.size),
                                    color = palette.text2,
                                    style = MaterialTheme.typography.bodySmall,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            if (tracks.size > 1) {
                                SecondaryButton(
                                    text = "Перемешать",
                                    onClick = {
                                        if (!vm.player.state.value.shuffle) vm.player.toggleShuffle()
                                        vm.player.play(tracks, tracks.randomOrNull()?.id)
                                    },
                                    icon = Icons.Rounded.Shuffle,
                                    compact = true,
                                )
                            }
                            if (isLocal) {
                                SecondaryButton(
                                    text = "Файлы",
                                    onClick = onImportLocal,
                                    icon = Icons.Rounded.FolderOpen,
                                    compact = true,
                                )
                            }
                        }
                    }
                }
            }

            if (isLocal) {
                item(key = "import") {
                    LocalImportBanner(vm, modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp))
                }
            }

            if (tracks.isEmpty()) {
                item(key = "empty") {
                    if (isLocal) {
                        EmptyHint(
                            icon = Icons.Rounded.FolderOpen,
                            title = "Локальных файлов нет",
                            text = "Добавьте музыку с устройства — она появится здесь и попадёт в «Мою волну».",
                            actionLabel = "Выбрать файлы",
                            onAction = onImportLocal,
                        )
                    } else {
                        EmptyHint(
                            icon = Icons.Rounded.PlaylistPlay,
                            title = "В плейлисте пока нет треков",
                            text = if (isCustom) {
                                "Откройте волну, поиск или другой плейлист и выберите «Ещё → Добавить в плейлист» у любого трека."
                            } else {
                                "Треки этого плейлиста не загружены. Откройте сервисы и нажмите «Синхронизировать»."
                            },
                            actionLabel = if (isCustom) "Открыть поиск" else "Открыть сервисы",
                            onAction = { onNavigate(if (isCustom) "search" else "services") },
                        )
                    }
                }
            } else {
                itemsIndexed(tracks, key = { _, t -> t.id }) { idx, track ->
                    PlayableTrackItem(
                        track = track,
                        contextTracks = tracks,
                        store = store,
                        playback = playback,
                        vm = vm,
                        index = idx + 1,
                        showProvider = !isLocal,
                        onAddToPlaylist = onAddToPlaylist,
                        onRemoveFromPlaylist = if (isCustom) ({ t -> vm.removeFromPlaylist(playlist.id, t.id) }) else null,
                        modifier = Modifier.padding(horizontal = 8.dp),
                    )
                }
            }
        }
    }

    if (confirmDelete) {
        ConfirmDialog(
            title = "Удалить плейлист?",
            text = "«${playlist.title}» и список треков в нём будут удалены. Сами треки останутся в библиотеке.",
            confirmLabel = "Удалить",
            danger = true,
            onConfirm = {
                confirmDelete = false
                vm.deletePlaylist(playlist.id)
                onBack()
            },
            onDismiss = { confirmDelete = false },
        )
    }
}
