package com.qpepmep.tishora.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.NewReleases
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Icon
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.R
import com.qpepmep.tishora.data.APP_VERSION
import com.qpepmep.tishora.data.GITHUB_URL
import com.qpepmep.tishora.data.Palette
import com.qpepmep.tishora.data.RELEASES_URL
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.THEMES
import com.qpepmep.tishora.data.WAVE_DIVERSITY
import com.qpepmep.tishora.data.WAVE_GENRES
import com.qpepmep.tishora.data.WAVE_LANGUAGES
import com.qpepmep.tishora.data.WAVE_PRESETS
import com.qpepmep.tishora.data.activeWaveProvider
import com.qpepmep.tishora.data.allPlaylists
import com.qpepmep.tishora.data.connectedIds
import com.qpepmep.tishora.data.wavePreset
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager

@Composable
fun SettingsScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    onNavigate: (String) -> Unit,
    onOpenWaveSettings: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val state = store.state
    val preset = wavePreset(state.waveMood)
    var showSleep by remember { mutableStateOf(false) }
    var confirmClearHistory by remember { mutableStateOf(false) }
    val sleepEndsAt = playback.sleepTimerEndsAt
    val sleepRemaining = sleepEndsAt?.let { (it - System.currentTimeMillis()).coerceAtLeast(0L) } ?: 0L

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(bottom = 24.dp),
    ) {
        Column(modifier = Modifier.padding(start = 18.dp, end = 18.dp, top = 12.dp, bottom = 4.dp)) {
            Text("Настройки", color = palette.text, style = MaterialTheme.typography.headlineMedium)
            Spacer(Modifier.height(2.dp))
            Text("Оформление, сервисы, волна и данные приложения", color = palette.text2, style = MaterialTheme.typography.bodySmall)
        }

        // ---------------------------------------------------------- Темы
        Column(modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp)) {
            SectionLabel("Оформление · ${THEMES.size} тем", modifier = Modifier.padding(horizontal = 4.dp, vertical = 6.dp))
            for (pair in THEMES.chunked(2)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(9.dp),
                ) {
                    for (theme in pair) {
                        ThemeCard(
                            theme = theme,
                            selected = state.theme == theme.id,
                            onClick = { vm.setTheme(theme.id) },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    if (pair.size == 1) Spacer(Modifier.weight(1f))
                }
            }
        }

        // ---------------------------------------------------------- Сервисы
        SectionLabel("Сервисы", modifier = Modifier.padding(start = 22.dp, top = 12.dp, bottom = 4.dp))
        Panel(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 4.dp),
            corner = 20.dp,
            contentPadding = PaddingValues(6.dp),
        ) {
            val connected = store.connectedIds()
            ActionRow(
                icon = Icons.Rounded.Palette,
                title = "Сервисы и интеграции",
                subtitle = if (connected.isEmpty()) {
                    if (store.local.isEmpty()) "Ничего не подключено" else "Только локальные файлы"
                } else {
                    "Подключено: ${connected.joinToString(", ") { com.qpepmep.tishora.data.ProviderMeta.label(it) }}"
                },
                onClick = { onNavigate("services") },
                trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp)) },
            )
            ActionRow(
                icon = Icons.Rounded.NewReleases,
                title = "Что нового",
                subtitle = "Версия $APP_VERSION · история выпусков",
                onClick = { onNavigate("versions") },
                trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp)) },
            )
        }

        // ---------------------------------------------------------- Плеер и волна
        SectionLabel("Плеер и волна", modifier = Modifier.padding(start = 22.dp, top = 12.dp, bottom = 4.dp))
        Panel(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 4.dp),
            corner = 20.dp,
            contentPadding = PaddingValues(6.dp),
        ) {
            val isVk = store.activeWaveProvider() == "vk"
            val filters = buildList {
                if (isVk) {
                    add("ВК Микс")
                    WAVE_GENRES.firstOrNull { it.id == state.waveVkGenre && it.rotorSeed != null }?.let { add(it.label) }
                } else {
                    add(preset.label)
                    WAVE_DIVERSITY.firstOrNull { it.id == state.waveDiversity && it.seed != null }?.let { add(it.label) }
                    WAVE_LANGUAGES.firstOrNull { it.id == state.waveLanguage && it.seed != null }?.let { add(it.label) }
                    WAVE_GENRES.firstOrNull { it.id == state.waveYandexGenre && it.rotorSeed != null }?.let { add(it.label) }
                }
            }
            ActionRow(
                icon = Icons.Rounded.Tune,
                title = "Настройки волны",
                subtitle = filters.joinToString(" · "),
                onClick = onOpenWaveSettings,
                trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp)) },
            )
            ActionRow(
                icon = Icons.Rounded.Bedtime,
                title = "Таймер сна",
                subtitle = if (sleepEndsAt != null) "Пауза через ${PlayerManager.formatTime(sleepRemaining)}" else "Выключен",
                onClick = { showSleep = true },
                tint = if (sleepEndsAt != null) palette.accent else null,
                trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp)) },
            )
        }

        // ---------------------------------------------------------- Данные
        SectionLabel("Данные на устройстве", modifier = Modifier.padding(start = 22.dp, top = 12.dp, bottom = 4.dp))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            StatTile(value = store.allPlaylists().size.toString(), label = "плейлист.", modifier = Modifier.weight(1f))
            StatTile(value = state.liked.size.toString(), label = "лайков", modifier = Modifier.weight(1f))
            StatTile(value = state.history.size.toString(), label = "в истории", modifier = Modifier.weight(1f))
            StatTile(value = store.local.size.toString(), label = "файлов", modifier = Modifier.weight(1f))
        }
        Panel(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 4.dp),
            corner = 20.dp,
            contentPadding = PaddingValues(6.dp),
        ) {
            ActionRow(
                icon = Icons.Rounded.History,
                title = "Очистить историю",
                subtitle = if (state.history.isEmpty()) "История пуста" else "${pluralTracks(state.history.size)} в истории",
                onClick = { confirmClearHistory = true },
                enabled = state.history.isNotEmpty(),
                tint = if (state.history.isNotEmpty()) MaterialTheme.colorScheme.error else palette.text3,
            )
        }
        Text(
            "Настройки, входы, библиотека, лайки и локальные файлы хранятся только в приватной папке приложения на этом устройстве (tishora.json) и никуда не отправляются, кроме запросов к API самих сервисов.",
            color = palette.text3,
            style = MaterialTheme.typography.bodySmall,
            modifier = Modifier.padding(horizontal = 20.dp, vertical = 8.dp),
        )

        // ---------------------------------------------------------- О приложении
        SectionLabel("О приложении", modifier = Modifier.padding(start = 22.dp, top = 8.dp, bottom = 4.dp))
        Panel(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 4.dp),
            corner = 22.dp,
            contentPadding = PaddingValues(16.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Image(
                    painter = painterResource(R.drawable.ic_launcher_legacy),
                    contentDescription = null,
                    modifier = Modifier
                        .size(52.dp)
                        .clip(RoundedCornerShape(15.dp)),
                )
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text("Tishora", color = palette.text, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                    Text("Версия $APP_VERSION для Android", color = palette.accent, style = MaterialTheme.typography.labelMedium)
                }
            }
            Spacer(Modifier.height(10.dp))
            Text(
                "Спокойный музыкальный плеер: Яндекс Музыка, VK Музыка, Spotify и локальные файлы в одном месте. Нативная версия для Android на Kotlin и Jetpack Compose — без рекламы, лент и лишнего шума.",
                color = palette.text2,
                style = MaterialTheme.typography.bodySmall,
            )
            Spacer(Modifier.height(10.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(palette.surface2)
                    .clickable { vm.openUrl(GITHUB_URL) }
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Rounded.Code, contentDescription = null, tint = palette.accent, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(9.dp))
                Text("Исходный код на GitHub", color = palette.text, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
                Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(18.dp))
            }
            Spacer(Modifier.height(6.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(palette.surface2)
                    .clickable { vm.openUrl(RELEASES_URL) }
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Rounded.NewReleases, contentDescription = null, tint = palette.accent, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(9.dp))
                Text("Выпуски Tishora", color = palette.text, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
                Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(18.dp))
            }
        }
        Spacer(Modifier.height(10.dp))
        Text(
            "Tishora · тихая музыка каждый день",
            color = palette.text3,
            style = MaterialTheme.typography.labelSmall,
            modifier = Modifier.fillMaxWidth(),
            textAlign = androidx.compose.ui.text.style.TextAlign.Center,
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
    if (confirmClearHistory) {
        ConfirmDialog(
            title = "Очистить историю?",
            text = "Список недавно прослушанных треков будет очищен. Лайки, плейлисты и локальные файлы останутся на месте.",
            confirmLabel = "Очистить",
            danger = true,
            onConfirm = {
                vm.clearHistory()
                confirmClearHistory = false
                vm.showMessage("История очищена")
            },
            onDismiss = { confirmClearHistory = false },
        )
    }
}

@Composable
private fun ThemeCard(
    theme: Palette,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalTishoraPalette.current
    val shape = RoundedCornerShape(18.dp)
    Column(
        modifier = modifier
            .clip(shape)
            .background(if (selected) palette.accent.copy(alpha = 0.10f) else palette.surface)
            .border(if (selected) 1.5.dp else 1.dp, if (selected) palette.accent else palette.border, shape)
            .clickable(onClick = onClick)
            .padding(7.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(62.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(theme.bg)
                .border(1.dp, theme.border, RoundedCornerShape(12.dp))
                .padding(8.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(
                    modifier = Modifier
                        .width(44.dp)
                        .clip(RoundedCornerShape(9.dp))
                        .background(theme.surface2)
                        .padding(6.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Box(
                        Modifier
                            .size(11.dp)
                            .clip(CircleShape)
                            .background(theme.accent),
                    )
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(4.dp)
                            .clip(RoundedCornerShape(50))
                            .background(theme.accent2),
                    )
                    Box(
                        Modifier
                            .fillMaxWidth(0.65f)
                            .height(4.dp)
                            .clip(RoundedCornerShape(50))
                            .background(theme.text3),
                    )
                }
                Spacer(Modifier.width(7.dp))
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Box(
                        Modifier
                            .fillMaxWidth(0.8f)
                            .height(6.dp)
                            .clip(RoundedCornerShape(50))
                            .background(theme.text.copy(alpha = 0.85f)),
                    )
                    Box(
                        Modifier
                            .fillMaxWidth(0.55f)
                            .height(4.dp)
                            .clip(RoundedCornerShape(50))
                            .background(theme.text3),
                    )
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(5.dp)
                            .clip(RoundedCornerShape(50))
                            .background(theme.track),
                    )
                }
            }
        }
        Spacer(Modifier.height(6.dp))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp, vertical = 1.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                theme.title,
                color = if (selected) palette.accent else palette.text,
                style = MaterialTheme.typography.labelLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (selected) {
                Box(
                    modifier = Modifier
                        .size(8.dp)
                        .clip(CircleShape)
                        .background(palette.accent),
                )
            }
        }
    }
}
