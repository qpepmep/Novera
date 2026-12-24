package com.qpepmep.tishora.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.RELEASES_URL
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.hasContent
import kotlinx.coroutines.flow.collectLatest

private val ROOT_TABS = listOf("home", "search", "library", "settings")

@Composable
fun TishoraRoot(vm: AppViewModel, onImportLocal: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val store by vm.store.collectAsStateWithLifecycle()
    val playback by vm.playback.collectAsStateWithLifecycle()
    val wave by vm.wave.collectAsStateWithLifecycle()
    val search by vm.search.collectAsStateWithLifecycle()

    var stack by rememberSaveable { mutableStateOf(listOf("home")) }
    var libraryTab by rememberSaveable { mutableStateOf("playlists") }
    var nowPlaying by rememberSaveable { mutableStateOf(false) }
    var authProvider by rememberSaveable { mutableStateOf<String?>(null) }
    var waveSettingsOpen by rememberSaveable { mutableStateOf(false) }
    var addToPlaylistTrack by remember { mutableStateOf<Track?>(null) }
    var createPlaylistOpen by rememberSaveable { mutableStateOf(false) }
    var createPlaylistTrack by remember { mutableStateOf<Track?>(null) }

    val snackbarHost = remember { SnackbarHostState() }
    val route = stack.lastOrNull() ?: "home"
    val hasContent = store.hasContent()

    LaunchedEffect(Unit) {
        vm.messages.collectLatest { message ->
            snackbarHost.currentSnackbarData?.dismiss()
            snackbarHost.showSnackbar(message = message, duration = SnackbarDuration.Short)
        }
    }

    // Если очередь очистили и трека больше нет — закрываем полноэкранный плеер.
    LaunchedEffect(playback.currentTrack) {
        if (playback.currentTrack == null && nowPlaying) nowPlaying = false
    }

    // Вернулись на экран-приветствие — закрываем плеер и вложенные экраны.
    LaunchedEffect(hasContent) {
        if (!hasContent) {
            nowPlaying = false
            stack = listOf("home")
        }
    }

    fun navigate(target: String) {
        when (target) {
            "history", "liked", "local" -> {
                libraryTab = target
                stack = listOf("library")
            }
            in ROOT_TABS -> stack = listOf(target)
            else -> if (stack.lastOrNull() != target) stack = stack + target
        }
    }

    fun goBack() {
        if (stack.size > 1) {
            stack = stack.dropLast(1)
        } else if (route != "home") {
            stack = listOf("home")
        }
    }

    BackHandler(enabled = stack.size > 1 || (route != "home" && hasContent)) { goBack() }

    val openAddToPlaylist: (Track) -> Unit = { track -> addToPlaylistTrack = track }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        GlowBackdrop(Modifier.fillMaxSize(), topFraction = 0.05f, bottomFraction = 0.92f)

        if (!hasContent) {
            GateScreen(
                vm = vm,
                onAuth = { authProvider = it },
                onImportLocal = onImportLocal,
            )
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.safeDrawing),
            ) {
                Box(modifier = Modifier.weight(1f)) {
                    when {
                        route == "home" -> HomeScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            wave = wave,
                            onOpenWaveSettings = { waveSettingsOpen = true },
                            onNavigate = ::navigate,
                            onAddToPlaylist = openAddToPlaylist,
                        )
                        route == "search" -> SearchScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            search = search,
                            onNavigate = ::navigate,
                            onAddToPlaylist = openAddToPlaylist,
                        )
                        route == "library" -> LibraryScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            tab = libraryTab,
                            onTabChange = { libraryTab = it },
                            onNavigate = ::navigate,
                            onCreatePlaylist = {
                                createPlaylistTrack = null
                                createPlaylistOpen = true
                            },
                            onImportLocal = onImportLocal,
                            onAddToPlaylist = openAddToPlaylist,
                        )
                        route == "settings" -> SettingsScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            onNavigate = ::navigate,
                            onOpenWaveSettings = { waveSettingsOpen = true },
                        )
                        route == "services" -> ServicesScreen(
                            vm = vm,
                            store = store,
                            onBack = ::goBack,
                            onAuth = { authProvider = it },
                            onImportLocal = onImportLocal,
                        )
                        route == "versions" -> VersionsScreen(
                            onBack = ::goBack,
                            onOpenReleases = { vm.openUrl(RELEASES_URL) },
                        )
                        route.startsWith("playlist:") -> PlaylistDetailScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            playlistId = route.removePrefix("playlist:"),
                            onBack = ::goBack,
                            onNavigate = ::navigate,
                            onImportLocal = onImportLocal,
                            onAddToPlaylist = openAddToPlaylist,
                        )
                        else -> HomeScreen(
                            vm = vm,
                            store = store,
                            playback = playback,
                            wave = wave,
                            onOpenWaveSettings = { waveSettingsOpen = true },
                            onNavigate = ::navigate,
                            onAddToPlaylist = openAddToPlaylist,
                        )
                    }
                }
                if (playback.hasTrack) {
                    MiniPlayer(vm = vm, playback = playback, onOpen = { nowPlaying = true })
                }
                if (route in ROOT_TABS) {
                    BottomNavBar(
                        current = route,
                        onSelect = { tab -> stack = listOf(tab) },
                    )
                }
            }
        }

        // ------------------------------------------------------------------ Полноэкранный плеер
        val nowPlayingVisible = nowPlaying && playback.currentTrack != null
        AnimatedVisibility(
            visible = nowPlayingVisible,
            enter = slideInVertically(initialOffsetY = { it }) + fadeIn(tween(180)),
            exit = slideOutVertically(targetOffsetY = { it }) + fadeOut(tween(160)),
            modifier = Modifier.fillMaxSize(),
        ) {
            NowPlayingScreen(
                vm = vm,
                store = store,
                playback = playback,
                onClose = { nowPlaying = false },
                onAddToPlaylist = openAddToPlaylist,
            )
        }

        // ------------------------------------------------------------------ Всплывающие сообщения
        // Рисуем поверх полноэкранного плеера, чтобы подтверждения действий были видны и там.
        SnackbarHost(
            hostState = snackbarHost,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .padding(horizontal = 14.dp)
                .padding(
                    bottom = when {
                        nowPlayingVisible -> 96.dp
                        !hasContent -> 12.dp
                        route in ROOT_TABS && playback.hasTrack -> 126.dp
                        route in ROOT_TABS -> 74.dp
                        playback.hasTrack -> 80.dp
                        else -> 14.dp
                    },
                ),
        ) { data ->
            Snackbar(
                snackbarData = data,
                shape = RoundedCornerShape(14.dp),
                containerColor = palette.surface3,
                contentColor = palette.text,
                actionColor = palette.accent,
            )
        }
    }

    // ------------------------------------------------------------------ Шиты и диалоги
    authProvider?.let { provider ->
        ProviderAuthSheet(
            provider = provider,
            vm = vm,
            store = store,
            onDismiss = { authProvider = null },
        )
    }

    if (waveSettingsOpen) {
        WaveSettingsSheet(
            vm = vm,
            store = store,
            onDismiss = { waveSettingsOpen = false },
        )
    }

    addToPlaylistTrack?.let { track ->
        AddToPlaylistSheet(
            vm = vm,
            store = store,
            track = track,
            onDismiss = { addToPlaylistTrack = null },
            onCreateNew = {
                createPlaylistTrack = track
                addToPlaylistTrack = null
                createPlaylistOpen = true
            },
        )
    }

    if (createPlaylistOpen) {
        CreatePlaylistDialog(
            vm = vm,
            initialTrack = createPlaylistTrack,
            onDismiss = {
                createPlaylistOpen = false
                createPlaylistTrack = null
            },
        )
    }
}

private data class NavItem(val route: String, val label: String, val icon: ImageVector)

@Composable
private fun BottomNavBar(
    current: String,
    onSelect: (String) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val items = listOf(
        NavItem("home", "Главная", Icons.Rounded.Home),
        NavItem("search", "Поиск", Icons.Rounded.Search),
        NavItem("library", "Медиатека", Icons.Rounded.LibraryMusic),
        NavItem("settings", "Настройки", Icons.Rounded.Settings),
    )
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(palette.surface),
    ) {
        HorizontalDivider(color = palette.border, thickness = 1.dp)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 6.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            for (item in items) {
                val selected = item.route == current
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(14.dp))
                        .clickable { onSelect(item.route) }
                        .padding(vertical = 3.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(50))
                            .background(if (selected) palette.accent.copy(alpha = 0.14f) else Color.Transparent)
                            .padding(horizontal = 15.dp, vertical = 3.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = item.icon,
                            contentDescription = item.label,
                            tint = if (selected) palette.accent else palette.text3,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = item.label,
                        color = if (selected) palette.accent else palette.text3,
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}
