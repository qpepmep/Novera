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
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.PlaylistPlay
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextFieldColors
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.WAVE_DIVERSITY
import com.qpepmep.tishora.data.WAVE_GENRES
import com.qpepmep.tishora.data.WAVE_LANGUAGES
import com.qpepmep.tishora.data.WAVE_PRESETS
import com.qpepmep.tishora.data.activeWaveProvider
import com.qpepmep.tishora.data.wavePreset
import com.qpepmep.tishora.playback.PlaybackUiState
import com.qpepmep.tishora.playback.PlayerManager

@Composable
fun tishoraFieldColors(): TextFieldColors {
    val palette = LocalTishoraPalette.current
    return OutlinedTextFieldDefaults.colors(
        focusedBorderColor = palette.accent,
        unfocusedBorderColor = palette.borderStrong,
        disabledBorderColor = palette.border,
        focusedContainerColor = palette.surface2,
        unfocusedContainerColor = palette.surface2,
        disabledContainerColor = palette.surface2,
        cursorColor = palette.accent,
        focusedTextColor = palette.text,
        unfocusedTextColor = palette.text,
        disabledTextColor = palette.text3,
        focusedLabelColor = palette.accent,
        unfocusedLabelColor = palette.text2,
        disabledLabelColor = palette.text3,
        focusedPlaceholderColor = palette.text3,
        unfocusedPlaceholderColor = palette.text3,
    )
}

// ------------------------------------------------------------------ Настройки «Моей волны»

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun WaveSettingsSheet(
    vm: AppViewModel,
    store: Store,
    onDismiss: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val state = store.state
    val preset = wavePreset(state.waveMood)
    val activeProvider = store.activeWaveProvider()
    val isVk = activeProvider == "vk"
    val vkSettings by vm.vkMixSettings.collectAsState()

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
                .verticalScroll(rememberScrollState())
                .imePadding()
                .padding(horizontal = 20.dp)
                .padding(bottom = 26.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(RoundedCornerShape(13.dp))
                        .background(palette.accent.copy(alpha = 0.15f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Tune, contentDescription = null, tint = palette.accent, modifier = Modifier.size(22.dp))
                }
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text("Настройки волны", color = palette.text, style = MaterialTheme.typography.titleLarge)
                    Text("Применяются сразу и сохраняются на устройстве", color = palette.text2, style = MaterialTheme.typography.bodySmall)
                }
                IconButton(onClick = onDismiss, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Rounded.Close, contentDescription = "Закрыть", tint = palette.text2, modifier = Modifier.size(22.dp))
                }
            }
            Spacer(Modifier.height(2.dp))

            if (store.providers.yandex.isConnected || store.providers.vk.isConnected) {
                SectionLabel("Источник волны")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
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
                Spacer(Modifier.height(2.dp))
            }

            if (isVk) {
                if (vkSettings.isNotEmpty()) {
                    for (category in vkSettings) {
                        if (category.options.isEmpty()) continue
                        SectionLabel(category.title)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            for (option in category.options) {
                                val selected = state.waveVkOptions[category.id].orEmpty().contains(option.id)
                                TishoraChip(
                                    text = option.title,
                                    selected = selected,
                                    onClick = { vm.toggleVkOption(category.id, option.id) },
                                )
                            }
                        }
                        Spacer(Modifier.height(2.dp))
                    }
                } else {
                    NoticeBanner("Настройки ВК Микса появятся после первой загрузки потока VK. Жанр можно выбрать уже сейчас.")
                }

                SectionLabel("Жанр")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (o in WAVE_GENRES) {
                        TishoraChip(text = o.label, selected = state.waveVkGenre == o.id, onClick = { vm.setWaveVkGenre(o.id) })
                    }
                }
                Spacer(Modifier.height(6.dp))
                NoticeBanner(
                    "«Любой жанр» — персональный поток VK Микса: настроение, узнаваемость и язык уходят в VK. Для выбранного жанра Tishora берёт чарт VK и порцию Микса и подбирает треки с учётом этих настроек.",
                )
            } else {
                SectionLabel("Настроение")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (p in WAVE_PRESETS) {
                        TishoraChip(text = p.label, selected = preset.id == p.id, onClick = { vm.setWaveMood(p.id) })
                    }
                }

                Spacer(Modifier.height(4.dp))
                SectionLabel("Жанр")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (o in WAVE_GENRES) {
                        TishoraChip(text = o.label, selected = state.waveYandexGenre == o.id, onClick = { vm.setWaveYandexGenre(o.id) })
                    }
                }

                Spacer(Modifier.height(4.dp))
                SectionLabel("Характер")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (o in WAVE_DIVERSITY) {
                        TishoraChip(text = o.label, selected = state.waveDiversity == o.id, onClick = { vm.setWaveDiversity(o.id) })
                    }
                }

                Spacer(Modifier.height(4.dp))
                SectionLabel("Язык")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (o in WAVE_LANGUAGES) {
                        TishoraChip(text = o.label, selected = state.waveLanguage == o.id, onClick = { vm.setWaveLanguage(o.id) })
                    }
                }

                Spacer(Modifier.height(6.dp))
                NoticeBanner(
                    "Если Яндекс Музыка не подключена или Rotor временно недоступен, волна собирается из лайков и истории прослушиваний с учётом настроения, жанра и языка.",
                )
            }
            Spacer(Modifier.height(4.dp))
            PrimaryButton(
                text = "Готово",
                onClick = onDismiss,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

// ------------------------------------------------------------------ Добавить в плейлист

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddToPlaylistSheet(
    vm: AppViewModel,
    store: Store,
    track: Track,
    onDismiss: () -> Unit,
    onCreateNew: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val playlists = store.customPlaylists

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
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(bottom = 26.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                CoverArt(cover = track.cover, title = track.title, modifier = Modifier.size(46.dp), corner = 11.dp)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text("Добавить в плейлист", color = palette.text, style = MaterialTheme.typography.titleLarge)
                    Text(
                        "${track.title} — ${track.artist.ifBlank { "Неизвестный исполнитель" }}",
                        color = palette.text2,
                        style = MaterialTheme.typography.bodySmall,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = onDismiss, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Rounded.Close, contentDescription = "Закрыть", tint = palette.text2, modifier = Modifier.size(22.dp))
                }
            }
            Spacer(Modifier.height(4.dp))

            if (playlists.isEmpty()) {
                Text(
                    "У вас пока нет своих плейлистов. Создайте первый — трек сразу окажется в нём.",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(vertical = 6.dp),
                )
            } else {
                playlists.forEach { pl ->
                    val already = track.id in pl.trackIds
                    val shape = RoundedCornerShape(16.dp)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .background(palette.surface2)
                            .border(1.dp, if (already) palette.accent.copy(alpha = 0.35f) else palette.border, shape)
                            .clickable {
                                if (!already) {
                                    vm.addToPlaylist(pl.id, track)
                                    onDismiss()
                                } else {
                                    vm.showMessage("Трек уже есть в этом плейлисте")
                                }
                            }
                            .padding(horizontal = 12.dp, vertical = 11.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CoverArt(cover = pl.cover, title = pl.title, modifier = Modifier.size(42.dp), corner = 10.dp, fallbackIcon = Icons.Rounded.PlaylistPlay)
                        Spacer(Modifier.width(11.dp))
                        Column(Modifier.weight(1f)) {
                            Text(pl.title, color = palette.text, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                if (already) "Уже в плейлисте · ${pluralTracks(pl.trackIds.size)}" else pluralTracks(pl.trackIds.size),
                                color = if (already) palette.accent else palette.text2,
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }
                        if (already) {
                            Icon(Icons.Rounded.CheckCircle, contentDescription = "Уже добавлен", tint = palette.accent, modifier = Modifier.size(20.dp))
                        } else {
                            Icon(Icons.Rounded.Add, contentDescription = "Добавить", tint = palette.text2, modifier = Modifier.size(21.dp))
                        }
                    }
                }
            }

            Spacer(Modifier.height(6.dp))
            SecondaryButton(
                text = "Создать новый плейлист",
                onClick = onCreateNew,
                icon = Icons.Rounded.PlaylistAdd,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

// ------------------------------------------------------------------ Создание плейлиста

@Composable
fun CreatePlaylistDialog(
    vm: AppViewModel,
    initialTrack: Track?,
    onDismiss: () -> Unit,
    onCreated: ((String) -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    var name by rememberSaveable { mutableStateOf("") }
    Dialog(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(24.dp))
                .background(palette.surface)
                .border(1.dp, palette.border, RoundedCornerShape(24.dp))
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text("Новый плейлист", color = palette.text, style = MaterialTheme.typography.titleLarge)
            if (initialTrack != null) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    CoverArt(cover = initialTrack.cover, title = initialTrack.title, modifier = Modifier.size(40.dp), corner = 10.dp)
                    Spacer(Modifier.width(10.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Первый трек", color = palette.text3, style = MaterialTheme.typography.labelSmall)
                        Text(
                            "${initialTrack.title} — ${initialTrack.artist.ifBlank { "Неизвестный исполнитель" }}",
                            color = palette.text2,
                            style = MaterialTheme.typography.bodySmall,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            } else {
                Text(
                    "Дайте плейлисту название — треки можно добавлять из любого списка через меню «Ещё».",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            OutlinedTextField(
                value = name,
                onValueChange = { if (it.length <= 80) name = it },
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                placeholder = { Text("Например, «Для дороги»") },
                shape = RoundedCornerShape(14.dp),
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Sentences,
                    imeAction = ImeAction.Done,
                ),
                colors = tishoraFieldColors(),
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SecondaryButton(
                    text = "Отмена",
                    onClick = onDismiss,
                    modifier = Modifier.weight(1f),
                )
                PrimaryButton(
                    text = "Создать",
                    onClick = {
                        val id = vm.createPlaylist(name, initialTrack)
                        vm.showMessage("Плейлист «${name.trim().ifEmpty { "Мой плейлист" }}» создан")
                        onCreated?.invoke(id)
                        onDismiss()
                    },
                    modifier = Modifier.weight(1f),
                    enabled = name.trim().isNotEmpty(),
                )
            }
        }
    }
}

// ------------------------------------------------------------------ Подтверждение действия

@Composable
fun ConfirmDialog(
    title: String,
    text: String,
    confirmLabel: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    danger: Boolean = false,
) {
    val palette = LocalTishoraPalette.current
    Dialog(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(24.dp))
                .background(palette.surface)
                .border(1.dp, palette.border, RoundedCornerShape(24.dp))
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(title, color = palette.text, style = MaterialTheme.typography.titleLarge)
            Text(text, color = palette.text2, style = MaterialTheme.typography.bodyMedium)
            Spacer(Modifier.height(2.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SecondaryButton(
                    text = "Отмена",
                    onClick = onDismiss,
                    modifier = Modifier.weight(1f),
                )
                if (danger) {
                    val error = MaterialTheme.colorScheme.error
                    val onError = MaterialTheme.colorScheme.onError
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(46.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(error)
                            .clickable(onClick = onConfirm),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(confirmLabel, color = onError, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
                    }
                } else {
                    PrimaryButton(
                        text = confirmLabel,
                        onClick = onConfirm,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

// ------------------------------------------------------------------ Таймер сна

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SleepTimerSheet(
    playback: PlaybackUiState,
    onSelect: (Int) -> Unit,
    onDismiss: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val endsAt = playback.sleepTimerEndsAt
    val remaining = endsAt?.let { (it - System.currentTimeMillis()).coerceAtLeast(0L) }
    val options = listOf(15, 30, 45, 60, 90, 120)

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
                .padding(horizontal = 20.dp)
                .padding(bottom = 26.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(RoundedCornerShape(13.dp))
                        .background(palette.accent.copy(alpha = 0.15f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Bedtime, contentDescription = null, tint = palette.accent, modifier = Modifier.size(22.dp))
                }
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text("Таймер сна", color = palette.text, style = MaterialTheme.typography.titleLarge)
                    Text(
                        if (remaining != null && remaining > 0) "Пауза через ${PlayerManager.formatTime(remaining)}" else "Музыка плавно остановится в выбранное время",
                        color = palette.text2,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            Spacer(Modifier.height(2.dp))
            options.chunked(3).forEach { rowOptions ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    for (minutes in rowOptions) {
                        val label = if (minutes >= 60) {
                            if (minutes % 60 == 0) "${minutes / 60} ч" else "${minutes / 60} ч ${minutes % 60} мин"
                        } else {
                            "$minutes мин"
                        }
                        SecondaryButton(
                            text = label,
                            onClick = {
                                onSelect(minutes)
                                onDismiss()
                            },
                            modifier = Modifier.weight(1f),
                            compact = true,
                        )
                    }
                }
            }
            if (endsAt != null) {
                Spacer(Modifier.height(2.dp))
                SecondaryButton(
                    text = "Выключить таймер",
                    onClick = {
                        onSelect(0)
                        onDismiss()
                    },
                    modifier = Modifier.fillMaxWidth(),
                    tint = MaterialTheme.colorScheme.error,
                    compact = true,
                )
            }
        }
    }
}
