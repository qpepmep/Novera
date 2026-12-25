package com.qpepmep.tishora.ui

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
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.WaveUiState
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.WAVE_DIVERSITY
import com.qpepmep.tishora.data.WAVE_GENRES
import com.qpepmep.tishora.data.WAVE_LANGUAGES
import com.qpepmep.tishora.data.WAVE_PRESETS
import com.qpepmep.tishora.data.WavePreset
import com.qpepmep.tishora.data.activeWaveProvider
import com.qpepmep.tishora.data.connectedIds
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.data.waveGenre
import com.qpepmep.tishora.data.wavePreset
import com.qpepmep.tishora.playback.PlaybackUiState

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun HomeScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    wave: WaveUiState,
    onOpenWaveSettings: () -> Unit,
    onNavigate: (String) -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val state = store.state
    val preset = wavePreset(state.waveMood)
    val activeProvider = store.activeWaveProvider()
    val isVk = activeProvider == "vk"
    val vkSettings by vm.vkMixSettings.collectAsState()
    val currentWaveTrackId = playback.currentTrack?.id
    val wavePlaying = playback.isPlaying && currentWaveTrackId != null &&
        wave.tracks.any { it.id == currentWaveTrackId }
    val scroll = rememberScrollState()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(scroll)
            .padding(bottom = 18.dp),
    ) {
        // ---------------------------------------------------------- Шапка
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 18.dp, end = 14.dp, top = 12.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(greetingForNow(), color = palette.text2, style = MaterialTheme.typography.bodySmall)
                Spacer(Modifier.height(2.dp))
                Text("Tishora", color = palette.text, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
            }
            Row(
                modifier = Modifier
                    .clip(RoundedCornerShape(50))
                    .background(palette.surface)
                    .border(1.dp, palette.border, RoundedCornerShape(50))
                    .clickable { onNavigate("services") }
                    .padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val connected = store.connectedIds()
                if (connected.isEmpty()) {
                    Icon(Icons.Rounded.MusicNote, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp))
                } else {
                    var first = true
                    for (p in connected) {
                        if (!first) Spacer(Modifier.width(2.dp))
                        first = false
                        ProviderLogo(p, size = 22.dp)
                    }
                }
                if (store.local.isNotEmpty()) {
                    Spacer(Modifier.width(4.dp))
                    ProviderLogo("local", size = 22.dp)
                }
            }
        }

        // ---------------------------------------------------------- Герой «Моя волна»
        Panel(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 8.dp),
            color = palette.surface,
            corner = 26.dp,
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 16.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(30.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(palette.accent.copy(alpha = 0.16f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.AutoAwesome, contentDescription = null, tint = palette.accent, modifier = Modifier.size(17.dp))
                }
                Spacer(Modifier.width(9.dp))
                Column(Modifier.weight(1f)) {
                    Text(
                        if (isVk) "ВК Микс" else "Моя волна",
                        color = palette.text,
                        style = MaterialTheme.typography.titleLarge,
                    )
                    Text(
                        text = if (isVk) "Персональные рекомендации ВКонтакте" else preset.label,
                        color = palette.accent,
                        style = MaterialTheme.typography.labelMedium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                when (wave.source) {
                    "yandex" -> SourcePill("Яндекс Rotor")
                    "vk" -> SourcePill("VK Микс")
                    "local" -> SourcePill("Локальная подборка")
                }
            }
            if (store.providers.yandex.isConnected || store.providers.vk.isConnected) {
                Spacer(Modifier.height(10.dp))
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(palette.surface2)
                        .padding(horizontal = 10.dp, vertical = 8.dp),
                ) {
                    Text("Источник волны", color = palette.text3, style = MaterialTheme.typography.labelSmall)
                    Spacer(Modifier.height(5.dp))
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        TishoraChip(
                            text = "Яндекс · Моя волна",
                            selected = activeProvider == "yandex",
                            onClick = { vm.setWaveProvider("yandex") },
                            enabled = store.providers.yandex.isConnected,
                        )
                        TishoraChip(
                            text = "ВК · ВК Микс",
                            selected = activeProvider == "vk",
                            onClick = { vm.setWaveProvider("vk") },
                            enabled = store.providers.vk.isConnected,
                        )
                    }
                }
            }
            Spacer(Modifier.height(10.dp))
            WaveArtwork(
                tracks = wave.tracks,
                onClick = { if (wave.tracks.isNotEmpty() && !wave.loading) vm.playWave() },
            )
            Spacer(Modifier.height(6.dp))
            Text(
                text = if (isVk) {
                    val vkGenre = waveGenre(state.waveVkGenre)
                    if (vkGenre.rotorSeed != null) {
                        "VK Микс и чарт VK по жанру «${vkGenre.label}» — с учётом настроения, разнообразия и языка."
                    } else {
                        "Без треков из плейлистов — только персональный поток VK Микса."
                    }
                } else {
                    preset.hint
                },
                color = palette.text2,
                style = MaterialTheme.typography.bodySmall,
                modifier = Modifier.padding(horizontal = 2.dp),
            )

            val summary = buildList {
                if (isVk) {
                    for (category in vkSettings) {
                        val selectedIds = state.waveVkOptions[category.id].orEmpty()
                        val labels = category.options.filter { it.id in selectedIds }.map { it.title }
                        if (labels.isNotEmpty()) add("${category.title}: ${labels.joinToString(", ")}")
                    }
                    waveGenre(state.waveVkGenre).takeIf { it.rotorSeed != null }?.let { add("Жанр: ${it.label.lowercase()}") }
                } else {
                    WAVE_DIVERSITY.firstOrNull { it.id == state.waveDiversity && it.seed != null }?.let { add("Разнообразие: ${it.label.lowercase()}") }
                    WAVE_LANGUAGES.firstOrNull { it.id == state.waveLanguage && it.seed != null }?.let { add("Язык: ${it.label.lowercase()}") }
                    WAVE_GENRES.firstOrNull { it.id == state.waveYandexGenre && it.rotorSeed != null }?.let { add("Жанр: ${it.label.lowercase()}") }
                }
            }
            if (summary.isNotEmpty()) {
                Spacer(Modifier.height(8.dp))
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(palette.surface2)
                        .clickable(onClick = onOpenWaveSettings)
                        .padding(horizontal = 10.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Rounded.Tune, contentDescription = null, tint = palette.text3, modifier = Modifier.size(15.dp))
                    Spacer(Modifier.width(7.dp))
                    Text(
                        summary.joinToString(" · "),
                        color = palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                        modifier = Modifier.weight(1f),
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }

            if (isVk) {
                Spacer(Modifier.height(10.dp))
                if (vkSettings.isNotEmpty()) {
                    Text(
                        "Настройки ВК Микса",
                        color = palette.text3,
                        style = MaterialTheme.typography.labelSmall,
                        modifier = Modifier.padding(horizontal = 2.dp),
                    )
                    Spacer(Modifier.height(2.dp))
                    for (category in vkSettings) {
                        if (category.options.isEmpty()) continue
                        Text(
                            category.title,
                            color = palette.text2,
                            style = MaterialTheme.typography.labelSmall,
                            modifier = Modifier.padding(start = 2.dp, top = 7.dp, bottom = 4.dp),
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            for (option in category.options) {
                                val selected = state.waveVkOptions[category.id].orEmpty().contains(option.id)
                                TishoraChip(
                                    text = option.title,
                                    selected = selected,
                                    onClick = { vm.toggleVkOption(category.id, option.id) },
                                )
                            }
                        }
                    }
                }
                Spacer(Modifier.height(8.dp))
                Text(
                    "Жанр",
                    color = palette.text3,
                    style = MaterialTheme.typography.labelSmall,
                    modifier = Modifier.padding(horizontal = 2.dp),
                )
                Spacer(Modifier.height(4.dp))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    for (g in WAVE_GENRES) {
                        TishoraChip(
                            text = g.label,
                            selected = state.waveVkGenre == g.id,
                            onClick = { vm.setWaveVkGenre(g.id) },
                        )
                    }
                }
            }

            Spacer(Modifier.height(13.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PrimaryButton(
                    text = if (waveLoadingFirst(wave)) {
                        if (isVk) "Собираем ВК Микс…" else "Собираем волну…"
                    } else if (wavePlaying) "Играет волна" else "Слушать волну",
                    onClick = {
                        if (wavePlaying) vm.player.pause() else vm.playWave()
                    },
                    modifier = Modifier.weight(1f),
                    enabled = wave.tracks.isNotEmpty() && !wave.loading,
                    loading = waveLoadingFirst(wave),
                    icon = if (wavePlaying) Icons.Rounded.GraphicEq else Icons.Rounded.PlayArrow,
                )
                Spacer(Modifier.width(8.dp))
                SecondaryButton(
                    text = "Другая",
                    onClick = { vm.shuffleWave() },
                    loading = wave.refreshing && wave.tracks.isNotEmpty(),
                    icon = Icons.Rounded.Shuffle,
                    compact = true,
                )
                Spacer(Modifier.width(8.dp))
                CircleIconButton(
                    icon = Icons.Rounded.Tune,
                    contentDescription = "Настройки волны",
                    onClick = onOpenWaveSettings,
                    background = palette.surface2,
                    bordered = true,
                    iconSize = 20.dp,
                )
            }
        }

        // ---------------------------------------------------------- Настроения (Моя волна Яндекса / локальная)
        if (!isVk) {
            FlowRow(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (p in WAVE_PRESETS) {
                    TishoraChip(
                        text = p.label,
                        selected = preset.id == p.id,
                        onClick = { vm.setWaveMood(p.id) },
                        enabled = !(preset.id == p.id && wave.refreshing && wave.tracks.isNotEmpty()),
                    )
                }
            }
        }

        Spacer(Modifier.height(8.dp))
        if (wave.notice != null) {
            NoticeBanner(
                text = wave.notice,
                modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp),
            )
        }
        if (wave.error != null) {
            ErrorBanner(
                message = wave.error,
                modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp),
                actionLabel = "Попробовать снова",
                onAction = { vm.loadWave(false) },
            )
        }

        Spacer(Modifier.height(6.dp))
        when {
            wave.loading && wave.tracks.isEmpty() -> {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 34.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp, modifier = Modifier.size(30.dp))
                    Spacer(Modifier.height(12.dp))
                    Text(
                        if (isVk) "Собираем ВК Микс под ваши настройки…" else "Собираем волну под ваше настроение…",
                        color = palette.text2,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            wave.tracks.isEmpty() && wave.error == null -> {
                EmptyHint(
                    icon = Icons.Rounded.AutoAwesome,
                    title = "Волна пока пуста",
                    text = "Подключите сервис или добавьте локальные файлы, и здесь появится персональная подборка.",
                    actionLabel = "Открыть сервисы",
                    onAction = { onNavigate("services") },
                )
            }
            wave.tracks.isNotEmpty() -> {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = 18.dp, end = 18.dp, top = 8.dp, bottom = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    SectionLabel("В подборке · ${pluralTracks(wave.tracks.size)}", modifier = Modifier.weight(1f))
                    if (wave.refreshing) {
                        CircularProgressIndicator(color = palette.accent, strokeWidth = 2.dp, modifier = Modifier.size(14.dp))
                    }
                }
                TrackListSection(
                    tracks = wave.tracks,
                    store = store,
                    playback = playback,
                    vm = vm,
                    onAddToPlaylist = onAddToPlaylist,
                    showProvider = true,
                    modifier = Modifier.padding(horizontal = 10.dp),
                )
            }
        }

        // ---------------------------------------------------------- Недавно слушали
        val recent = state.history.asSequence().mapNotNull { store.findTrack(it) }.distinctBy { it.id }.take(30).toList()
        if (recent.isNotEmpty()) {
            Spacer(Modifier.height(10.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SectionLabel("Недавно слушали", modifier = Modifier.weight(1f))
                Text(
                    "Вся история",
                    color = palette.accent,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { onNavigate("history") }
                        .padding(horizontal = 6.dp, vertical = 4.dp),
                )
            }
            TrackListSection(
                tracks = recent,
                store = store,
                playback = playback,
                vm = vm,
                onAddToPlaylist = onAddToPlaylist,
                showProvider = true,
                limit = 5,
                modifier = Modifier.padding(horizontal = 10.dp),
            )
        }
    }
}

@Composable
private fun SourcePill(text: String) {
    val palette = LocalTishoraPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(palette.accent.copy(alpha = 0.12f))
            .padding(horizontal = 9.dp, vertical = 4.dp),
    ) {
        Text(text, color = palette.accent, style = MaterialTheme.typography.labelSmall, maxLines = 1)
    }
}

private fun waveLoadingFirst(wave: WaveUiState): Boolean = wave.loading && wave.tracks.isEmpty()

@Composable
private fun WaveArtwork(tracks: List<Track>, onClick: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val center = tracks.getOrNull(0)
    val left = tracks.getOrNull(1) ?: center
    val right = tracks.getOrNull(2) ?: tracks.getOrNull(1) ?: center
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(168.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(
                Brush.radialGradient(
                    listOf(
                        palette.accent.copy(alpha = 0.16f),
                        palette.accent2.copy(alpha = 0.05f),
                        Color.Transparent,
                    ),
                ),
            )
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        if (center == null) {
            Box(
                modifier = Modifier
                    .size(112.dp)
                    .clip(RoundedCornerShape(26.dp))
                    .background(Brush.linearGradient(listOf(palette.surface3, palette.surface2)))
                    .border(1.dp, palette.border, RoundedCornerShape(26.dp)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Rounded.GraphicEq, contentDescription = null, tint = palette.accent.copy(alpha = 0.8f), modifier = Modifier.size(46.dp))
            }
        } else {
            Box(
                modifier = Modifier
                    .offset(x = (-82).dp, y = 8.dp)
                    .rotate(-9f),
            ) {
                CoverArt(cover = left?.cover, title = left?.title.orEmpty(), modifier = Modifier.size(92.dp), corner = 20.dp)
            }
            Box(
                modifier = Modifier
                    .offset(x = 82.dp, y = 8.dp)
                    .rotate(9f),
            ) {
                CoverArt(cover = right?.cover, title = right?.title.orEmpty(), modifier = Modifier.size(92.dp), corner = 20.dp)
            }
            Box(
                modifier = Modifier
                    .offset(y = (-4).dp)
                    .shadow(
                        elevation = 18.dp,
                        shape = RoundedCornerShape(26.dp),
                        ambientColor = palette.accent.copy(alpha = 0.30f),
                        spotColor = palette.accent.copy(alpha = 0.30f),
                    )
                    .border(1.dp, palette.accent.copy(alpha = 0.35f), RoundedCornerShape(26.dp)),
            ) {
                CoverArt(cover = center.cover, title = center.title, modifier = Modifier.size(124.dp), corner = 26.dp)
            }
            if (tracks.isNotEmpty()) {
                Box(
                    modifier = Modifier
                        .offset(y = 40.dp)
                        .size(38.dp)
                        .clip(CircleShape)
                        .background(palette.accent.copy(alpha = 0.94f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.PlayArrow, contentDescription = null, tint = palette.onAccent, modifier = Modifier.size(24.dp))
                }
            }
        }
    }
}
