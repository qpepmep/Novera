package com.qpepmep.tishora.ui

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
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Refresh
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.ProviderActionUi
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.lib
import com.qpepmep.tishora.data.connectedIds

private val HOW_TO: Map<String, List<String>> = mapOf(
    "yandex" to listOf(
        "Нажмите «Войти через Яндекс» — Tishora покажет код и откроет ya.ru/device в браузере.",
        "Введите код на сайте Яндекса и подтвердите вход под своим Яндекс ID. Пароль вводится только на сайте Яндекса.",
        "Вернитесь в Tishora: вход завершится сам, библиотека и плейлисты синхронизируются, а «Моя волна» начнёт получать рекомендации Rotor.",
        "Если включён VPN с зарубежным сервером, Яндекс Музыка может отвечать HTTP 451 — отключите VPN или выберите российский сервер.",
    ),
    "vk" to listOf(
        "Нажмите «Войти через VK» — откроется страница входа VK внутри приложения.",
        "Войдите в аккаунт и разрешите доступ к музыке.",
        "После перенаправления на oauth.vk.ru/blank.html#access_token=… Tishora сама перехватит токен и синхронизирует библиотеку.",
        "Если страница входа не загрузилась, скопируйте ссылку после входа или токен и вставьте в поле «Уже есть токен или ссылка?».",
    ),
    "spotify" to listOf(
        "Создайте приложение в Spotify Developer Dashboard (Create app). Для Web API нужна подписка Spotify Premium у владельца приложения, остальные аккаунты добавляются в User Management (до 5 человек).",
        "Добавьте Redirect URI: http://127.0.0.1:47317/__tishora/spotify/callback. Если порт 47317 занят, Tishora возьмёт следующий свободный из диапазона 47317–47356 — добавьте и его.",
        "Скопируйте Client ID приложения, вставьте его в окно входа и нажмите «Войти через Spotify» — браузер откроет страницу согласия.",
        "После возврата на localhost вход завершится автоматически, даже если просто вернуться в Tishora. Играют 30-секундные превью; полные треки открываются в приложении Spotify.",
    ),
)

@Composable
fun ServicesScreen(
    vm: AppViewModel,
    store: Store,
    onBack: () -> Unit,
    onAuth: (String) -> Unit,
    onImportLocal: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val actions by vm.providerActions.collectAsStateWithLifecycle()
    val localImport by vm.localImport.collectAsStateWithLifecycle()

    Column(modifier = Modifier.fillMaxSize()) {
        PageHeader(
            title = "Сервисы и интеграции",
            eyebrow = "Подключения",
            subtitle = "Яндекс Музыка, VK Музыка, Spotify и локальные файлы. Токены и ключи хранятся только на этом устройстве.",
            onBack = onBack,
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 14.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(11.dp),
        ) {
            for (info in PROVIDERS) {
                ProviderCard(
                    info = info,
                    connected = when (info.id) {
                        "yandex" -> store.providers.yandex.isConnected
                        "vk" -> store.providers.vk.isConnected
                        else -> store.providers.spotify.isConnected
                    },
                    action = actions[info.id] ?: ProviderActionUi(),
                    store = store,
                    onAuth = { onAuth(info.id) },
                    onSync = { vm.syncProvider(info.id) },
                    onDisconnect = { vm.disconnect(info.id) },
                )
            }

            // Локальные файлы
            Panel(
                modifier = Modifier.fillMaxWidth(),
                corner = 22.dp,
                contentPadding = PaddingValues(16.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    ProviderLogo("local", size = 44.dp)
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Локальные файлы", color = palette.text, style = MaterialTheme.typography.titleMedium)
                        Text(
                            if (store.local.isEmpty()) "Файлы ещё не добавлены" else "${pluralTracks(store.local.size)} на устройстве",
                            color = palette.text2,
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    StatusPill(connected = store.local.isNotEmpty(), connectedText = "${store.local.size} файлов", disconnectedText = "Пусто")
                }
                Spacer(Modifier.height(10.dp))
                Text(
                    "MP3, FLAC, WAV, OGG, M4A и AAC. Tishora копирует выбранные файлы в приватную папку приложения, читает метаданные и обложки и включает их в «Мою волну». Файлы никуда не загружаются и удаляются вместе с приложением.",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                )
                Spacer(Modifier.height(12.dp))
                PrimaryButton(
                    text = if (localImport.running) "Импортируем файлы…" else "Добавить файлы",
                    onClick = onImportLocal,
                    modifier = Modifier.fillMaxWidth(),
                    icon = Icons.Rounded.FolderOpen,
                    loading = localImport.running,
                    enabled = !localImport.running,
                    compact = true,
                )
                Spacer(Modifier.height(8.dp))
                LocalImportBanner(vm)
            }

            Panel(
                modifier = Modifier.fillMaxWidth(),
                color = palette.surface2,
                corner = 18.dp,
                contentPadding = PaddingValues(14.dp),
            ) {
                Text(
                    "Tishora не хранит пароли и не использует сторонние серверы. Запросы идут напрямую в API сервисов: api.music.yandex.net, api.vk.ru и api.spotify.com. API Яндекс Музыки и VK Музыки неофициальные, поэтому набор методов может измениться со стороны сервисов.",
                    color = palette.text2,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

@Composable
private fun StatusPill(
    connected: Boolean,
    connectedText: String = "Подключён",
    disconnectedText: String = "Не подключён",
) {
    val palette = LocalTishoraPalette.current
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(if (connected) palette.accent.copy(alpha = 0.14f) else palette.surface2)
            .border(1.dp, if (connected) palette.accent.copy(alpha = 0.35f) else palette.border, RoundedCornerShape(50))
            .padding(horizontal = 9.dp, vertical = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (connected) {
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(palette.accent),
            )
            Spacer(Modifier.width(6.dp))
        }
        Text(
            text = if (connected) connectedText else disconnectedText,
            color = if (connected) palette.accent else palette.text3,
            style = MaterialTheme.typography.labelSmall,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
        )
    }
}

@Composable
private fun ProviderCard(
    info: ProviderInfo,
    connected: Boolean,
    action: ProviderActionUi,
    store: Store,
    onAuth: () -> Unit,
    onSync: () -> Unit,
    onDisconnect: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val lib = store.lib(info.id)
    var howToOpen by remember { mutableStateOf(false) }
    var confirmDisconnect by remember { mutableStateOf(false) }

    Panel(
        modifier = Modifier.fillMaxWidth(),
        corner = 22.dp,
        contentPadding = PaddingValues(16.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            ProviderLogo(info.id, size = 46.dp)
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Text(info.name, color = palette.text, style = MaterialTheme.typography.titleMedium)
                Spacer(Modifier.height(1.dp))
                Text(info.tag, color = palette.text2, style = MaterialTheme.typography.labelSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Spacer(Modifier.width(6.dp))
            StatusPill(connected)
        }
        Spacer(Modifier.height(10.dp))

        if (!connected) {
            Text(info.description, color = palette.text2, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(12.dp))
        } else {
            val user = lib.user
            if (user != null && (user.name.isNotBlank() || user.login.isNotBlank())) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(palette.surface2)
                        .padding(horizontal = 11.dp, vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = palette.accent, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Column(Modifier.weight(1f)) {
                        Text(
                            user.name.ifBlank { user.login },
                            color = palette.text,
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        val sub = buildString {
                            if (user.login.isNotBlank() && user.login != user.name) append("@${user.login}")
                            if (user.product.isNotBlank()) {
                                if (isNotEmpty()) append(" · ")
                                append(user.product)
                            }
                        }
                        if (sub.isNotBlank()) {
                            Text(sub, color = palette.text2, style = MaterialTheme.typography.labelSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                Spacer(Modifier.height(9.dp))
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(
                        "${pluralTracks(lib.tracks.size)} · ${pluralPlaylists(lib.playlists.size)}",
                        color = palette.text,
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.Medium,
                    )
                    Spacer(Modifier.height(1.dp))
                    Text(
                        "Синхронизировано: ${formatSyncTime(lib.synced)}",
                        color = palette.text2,
                        style = MaterialTheme.typography.labelSmall,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            if (info.id == "spotify") {
                Spacer(Modifier.height(8.dp))
                Text(
                    "Воспроизводятся только 30-секундные превью из preview_url; полные треки открываются в Spotify.",
                    color = palette.text3,
                    style = MaterialTheme.typography.labelSmall,
                )
            }
            Spacer(Modifier.height(11.dp))
        }

        if (action.error != null) {
            ErrorBanner(
                message = action.error.orEmpty(),
                modifier = Modifier.padding(bottom = 10.dp),
                actionLabel = if (connected) "Синхронизировать снова" else null,
                onAction = if (connected) onSync else null,
            )
        }

        if (connected) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PrimaryButton(
                    text = if (action.syncing) "Синхронизируем…" else "Синхронизировать",
                    onClick = onSync,
                    modifier = Modifier.weight(1f),
                    icon = Icons.Rounded.Refresh,
                    loading = action.syncing,
                    enabled = !action.syncing,
                    compact = true,
                )
                SecondaryButton(
                    text = "Отключить",
                    onClick = { confirmDisconnect = true },
                    tint = MaterialTheme.colorScheme.error,
                    compact = true,
                )
            }
        } else {
            PrimaryButton(
                text = info.action,
                onClick = onAuth,
                modifier = Modifier.fillMaxWidth(),
                loading = action.syncing && action.error == null,
                compact = true,
            )
        }

        Spacer(Modifier.height(6.dp))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .clickable { howToOpen = !howToOpen }
                .padding(horizontal = 4.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "Как подключить",
                color = palette.text2,
                style = MaterialTheme.typography.labelLarge,
                modifier = Modifier.weight(1f),
            )
            Icon(
                imageVector = if (howToOpen) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                contentDescription = null,
                tint = palette.text3,
                modifier = Modifier.size(20.dp),
            )
        }
        if (howToOpen) {
            Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                HOW_TO[info.id].orEmpty().forEachIndexed { idx, step ->
                    Row(verticalAlignment = Alignment.Top) {
                        Box(
                            modifier = Modifier
                                .size(20.dp)
                                .clip(CircleShape)
                                .background(palette.accent.copy(alpha = 0.15f)),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                (idx + 1).toString(),
                                color = palette.accent,
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.Bold,
                            )
                        }
                        Spacer(Modifier.width(8.dp))
                        Text(step, color = palette.text2, style = MaterialTheme.typography.bodySmall, modifier = Modifier.weight(1f))
                    }
                }
            }
        }
    }

    if (confirmDisconnect) {
        ConfirmDialog(
            title = "Отключить ${ProviderMeta.label(info.id)}?",
            text = "Токен и синхронизированная библиотека сервиса будут удалены с устройства. Треки из этого сервиса исчезнут из медиатеки; если они играли в очереди, воспроизведение остановится.",
            confirmLabel = "Отключить",
            danger = true,
            onConfirm = {
                confirmDisconnect = false
                onDisconnect()
            },
            onDismiss = { confirmDisconnect = false },
        )
    }
}
