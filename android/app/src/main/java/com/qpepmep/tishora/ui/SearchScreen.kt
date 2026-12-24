package com.qpepmep.tishora.ui

import androidx.compose.foundation.background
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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.SearchOff
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.SearchUiState
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.SearchEntity
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.connectedIds
import com.qpepmep.tishora.playback.PlaybackUiState

@Composable
fun SearchScreen(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    search: SearchUiState,
    onNavigate: (String) -> Unit,
    onAddToPlaylist: (Track) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val keyboard = LocalSoftwareKeyboardController.current
    var query by rememberSaveable { mutableStateOf(search.query) }
    val connected = store.connectedIds()

    fun submit() {
        val q = query.trim()
        if (q.isEmpty()) return
        keyboard?.hide()
        vm.runSearch(q)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.padding(start = 18.dp, end = 14.dp, top = 12.dp, bottom = 4.dp)) {
            Text("Поиск", color = palette.text, style = MaterialTheme.typography.headlineMedium)
            Spacer(Modifier.height(2.dp))
            Text(
                text = buildString {
                    if (connected.isNotEmpty()) {
                        append("Ищем в: ")
                        append(connected.joinToString(", ") { ProviderMeta.label(it) })
                    } else {
                        append("Подключённых сервисов нет")
                    }
                    if (store.local.isNotEmpty()) {
                        if (this.isNotEmpty()) append(" · ")
                        append("локальные файлы (${store.local.size})")
                    }
                },
                color = palette.text2,
                style = MaterialTheme.typography.bodySmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 14.dp, end = 14.dp, top = 6.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                modifier = Modifier.weight(1f),
                singleLine = true,
                placeholder = { Text("Треки, исполнители, альбомы…", maxLines = 1) },
                leadingIcon = {
                    Icon(Icons.Rounded.Search, contentDescription = null, tint = palette.text3, modifier = Modifier.size(20.dp))
                },
                trailingIcon = {
                    if (query.isNotEmpty()) {
                        IconButton(
                            onClick = {
                                query = ""
                                vm.clearSearch()
                            },
                            modifier = Modifier.size(34.dp),
                        ) {
                            Icon(Icons.Rounded.Close, contentDescription = "Очистить", tint = palette.text3, modifier = Modifier.size(18.dp))
                        }
                    }
                },
                shape = RoundedCornerShape(16.dp),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { submit() }),
                colors = tishoraFieldColors(),
            )
            Spacer(Modifier.width(8.dp))
            CircleIconButton(
                icon = Icons.Rounded.Search,
                contentDescription = "Найти",
                onClick = { submit() },
                background = if (query.isNotBlank()) palette.accent else palette.surface3,
                tint = if (query.isNotBlank()) palette.onAccent else palette.text3,
            )
        }

        Box(modifier = Modifier.weight(1f)) {
            when {
                search.loading -> {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 46.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp, modifier = Modifier.size(30.dp))
                        Spacer(Modifier.height(12.dp))
                        Text("Ищем «${search.query}»…", color = palette.text2, style = MaterialTheme.typography.bodySmall)
                    }
                }
                !search.searched && search.errors.isEmpty() -> {
                    EmptyHint(
                        icon = Icons.Rounded.Search,
                        title = "Что послушаем?",
                        text = "Введите название трека, исполнителя или альбома. Поиск идёт по каталогам подключённых сервисов и локальным файлам.",
                        actionLabel = if (connected.isEmpty() && store.local.isEmpty()) "Открыть сервисы" else null,
                        onAction = if (connected.isEmpty() && store.local.isEmpty()) ({ onNavigate("services") }) else null,
                    )
                }
                else -> SearchResults(
                    vm = vm,
                    store = store,
                    playback = playback,
                    search = search,
                    onAddToPlaylist = onAddToPlaylist,
                    onRetry = { submit() },
                    onNavigate = onNavigate,
                )
            }
        }
    }
}

@Composable
private fun SearchResults(
    vm: AppViewModel,
    store: Store,
    playback: PlaybackUiState,
    search: SearchUiState,
    onAddToPlaylist: (Track) -> Unit,
    onRetry: () -> Unit,
    onNavigate: (String) -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val empty = search.tracks.isEmpty() && search.artists.isEmpty() && search.albums.isEmpty() && search.playlists.isEmpty() && search.errors.isEmpty()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 18.dp),
    ) {
        if (search.errors.isNotEmpty()) {
            item(key = "errors") {
                Column(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    for ((provider, message) in search.errors) {
                        ErrorBanner(
                            message = "Поиск в ${ProviderMeta.label(provider)}: $message",
                            actionLabel = "Повторить",
                            onAction = onRetry,
                        )
                    }
                }
            }
        }

        if (empty) {
            item(key = "empty") {
                EmptyHint(
                    icon = Icons.Rounded.SearchOff,
                    title = "Ничего не нашлось",
                    text = "По запросу «${search.query}» ничего нет. Попробуйте изменить запрос или подключить ещё один сервис.",
                    actionLabel = "Открыть сервисы",
                    onAction = { onNavigate("services") },
                )
            }
        }

        if (search.tracks.isNotEmpty()) {
            item(key = "tracks-header") {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = 18.dp, end = 18.dp, top = 10.dp, bottom = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    SectionLabel("Треки · ${pluralTracks(search.tracks.size)}", modifier = Modifier.weight(1f))
                    if (search.localCount > 0) {
                        Text("включая локальные: ${search.localCount}", color = palette.text3, style = MaterialTheme.typography.labelSmall)
                    }
                }
            }
            items(search.tracks, key = { "track:${it.id}" }) { track ->
                PlayableTrackItem(
                    track = track,
                    contextTracks = search.tracks,
                    store = store,
                    playback = playback,
                    vm = vm,
                    showProvider = true,
                    onAddToPlaylist = onAddToPlaylist,
                    modifier = Modifier.padding(horizontal = 8.dp),
                )
            }
        }

        if (search.artists.isNotEmpty()) {
            item(key = "artists") {
                EntitySection(vm, "Исполнители", search.artists, round = true)
            }
        }
        if (search.albums.isNotEmpty()) {
            item(key = "albums") {
                EntitySection(vm, "Альбомы", search.albums, round = false)
            }
        }
        if (search.playlists.isNotEmpty()) {
            item(key = "playlists") {
                EntitySection(vm, "Плейлисты", search.playlists, round = false)
            }
        }
    }
}

@Composable
private fun EntitySection(
    vm: AppViewModel,
    title: String,
    entities: List<SearchEntity>,
    round: Boolean,
) {
    Column(modifier = Modifier.padding(top = 10.dp)) {
        SectionLabel(title, modifier = Modifier.padding(horizontal = 18.dp, vertical = 4.dp))
        LazyRow(
            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(entities, key = { "${it.provider}|${it.title}|${it.url}" }) { entity ->
                EntityCard(entity = entity, round = round, onClick = { vm.openUrl(entity.url) })
            }
        }
    }
}

@Composable
private fun EntityCard(
    entity: SearchEntity,
    round: Boolean,
    onClick: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    Column(
        modifier = Modifier
            .width(136.dp)
            .clip(RoundedCornerShape(18.dp))
            .background(palette.surface)
            .clickable(enabled = entity.url.isNotBlank(), onClick = onClick)
            .padding(8.dp),
    ) {
        Box {
            if (round) {
                Box(modifier = Modifier.size(120.dp).clip(CircleShape)) {
                    CoverArt(cover = entity.cover, title = entity.title, modifier = Modifier.fillMaxSize(), corner = 60.dp, fallbackIcon = Icons.Rounded.Search)
                }
            } else {
                CoverArt(cover = entity.cover, title = entity.title, modifier = Modifier.size(120.dp), corner = 14.dp, fallbackIcon = Icons.Rounded.Search)
            }
            if (entity.provider.isNotBlank()) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(4.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .background(palette.bg),
                ) {
                    ProviderLogo(entity.provider, size = 22.dp, modifier = Modifier.padding(2.dp))
                }
            }
        }
        Spacer(Modifier.height(7.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = entity.title,
                color = palette.text,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )
            if (entity.url.isNotBlank()) {
                Spacer(Modifier.width(3.dp))
                Icon(Icons.Rounded.OpenInNew, contentDescription = null, tint = palette.text3, modifier = Modifier.size(12.dp))
            }
        }
        if (entity.subtitle.isNotBlank()) {
            Text(
                text = entity.subtitle,
                color = palette.text2,
                style = MaterialTheme.typography.labelSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
