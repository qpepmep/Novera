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
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.R
import com.qpepmep.tishora.data.APP_VERSION
import com.qpepmep.tishora.data.connectedIds

data class ProviderInfo(
    val id: String,
    val name: String,
    val tag: String,
    val description: String,
    val action: String,
)

val PROVIDERS: List<ProviderInfo> = listOf(
    ProviderInfo(
        id = "yandex",
        name = "Яндекс Музыка",
        tag = "Вход по коду · Rotor",
        description = "Вход через Яндекс ID по коду на ya.ru/device. Треки играют по подписке Яндекс Плюс, без неё доступен предпросмотр.",
        action = "Войти через Яндекс",
    ),
    ProviderInfo(
        id = "vk",
        name = "VK Музыка",
        tag = "Вход в приложении · каталог VK",
        description = "Войдите через VK прямо в приложении или вставьте ссылку после входа либо токен. Каталог VK Музыки поддерживается современными токенами.",
        action = "Войти через VK",
    ),
    ProviderInfo(
        id = "spotify",
        name = "Spotify",
        tag = "Client ID + PKCE · превью 30 сек",
        description = "Личное приложение Spotify: укажите Client ID из Developer Dashboard и войдите в браузере. Играют 30-секундные превью.",
        action = "Войти через Spotify",
    ),
)

@Composable
fun GateScreen(
    vm: AppViewModel,
    onAuth: (String) -> Unit,
    onImportLocal: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    val store by vm.store.collectAsStateWithLifecycle()
    val localImport by vm.localImport.collectAsStateWithLifecycle()
    val content = Modifier
        .fillMaxSize()
        .windowInsetsPadding(WindowInsets.safeDrawing)
        .imePadding()
        .verticalScroll(rememberScrollState())
        .padding(horizontal = 20.dp)

    Column(modifier = content) {
        Spacer(Modifier.height(26.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Image(
                painter = painterResource(R.drawable.ic_launcher_legacy),
                contentDescription = null,
                modifier = Modifier
                    .size(40.dp)
                    .clip(RoundedCornerShape(11.dp)),
            )
            Spacer(Modifier.width(10.dp))
            Text("Tishora", color = palette.text, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
        }
        Spacer(Modifier.height(30.dp))
        Text(
            text = "Первый шаг",
            color = palette.accent,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.fillMaxWidth(),
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(8.dp))
        Text(
            text = "Подключите сервис,\nчтобы слушать музыку",
            color = palette.text,
            style = MaterialTheme.typography.displaySmall,
            textAlign = TextAlign.Center,
            modifier = Modifier.fillMaxWidth(),
        )
        Spacer(Modifier.height(10.dp))
        Text(
            text = "Подключите любой сервис или добавьте файлы с устройства — после этого откроется плеер. Встроенных демо-треков в Tishora нет.",
            color = palette.text2,
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 6.dp),
        )
        Spacer(Modifier.height(26.dp))

        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            for (info in PROVIDERS) {
                Panel(
                    modifier = Modifier.fillMaxWidth(),
                    corner = 20.dp,
                    contentPadding = PaddingValues(15.dp),
                    onClick = { onAuth(info.id) },
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        ProviderLogo(info.id, size = 46.dp)
                        Spacer(Modifier.width(13.dp))
                        Column(Modifier.weight(1f)) {
                            Text(info.name, color = palette.text, style = MaterialTheme.typography.titleMedium)
                            Spacer(Modifier.height(2.dp))
                            Text(info.tag, color = palette.accent, style = MaterialTheme.typography.labelSmall)
                        }
                        Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = palette.text3, modifier = Modifier.size(22.dp))
                    }
                    Spacer(Modifier.height(10.dp))
                    Text(info.description, color = palette.text2, style = MaterialTheme.typography.bodySmall)
                    Spacer(Modifier.height(12.dp))
                    PrimaryButton(
                        text = info.action,
                        onClick = { onAuth(info.id) },
                        modifier = Modifier.fillMaxWidth(),
                        compact = true,
                    )
                }
            }

            Panel(
                modifier = Modifier.fillMaxWidth(),
                corner = 20.dp,
                contentPadding = PaddingValues(15.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(46.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(palette.accent.copy(alpha = 0.14f))
                            .border(1.dp, palette.accent.copy(alpha = 0.25f), RoundedCornerShape(12.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.FolderOpen, contentDescription = null, tint = palette.accent, modifier = Modifier.size(24.dp))
                    }
                    Spacer(Modifier.width(13.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Локальные файлы", color = palette.text, style = MaterialTheme.typography.titleMedium)
                        Spacer(Modifier.height(2.dp))
                        Text(
                            if (localImport.running) "Импортируем файлы…" else "MP3, FLAC, WAV, OGG, M4A — хранятся на устройстве",
                            color = palette.text2,
                            style = MaterialTheme.typography.labelSmall,
                        )
                    }
                }
                Spacer(Modifier.height(12.dp))
                SecondaryButton(
                    text = if (store.local.isNotEmpty()) "Добавить ещё файлы" else "Добавить файлы",
                    onClick = onImportLocal,
                    modifier = Modifier.fillMaxWidth(),
                    icon = Icons.Rounded.FolderOpen,
                    compact = true,
                    enabled = !localImport.running,
                    loading = localImport.running,
                )
                if (localImport.failures.isNotEmpty() && !localImport.running) {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        "Не удалось добавить файлов: ${localImport.failures.size}",
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }

        Spacer(Modifier.height(22.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .background(palette.surface2)
                    .padding(horizontal = 9.dp, vertical = 4.dp),
            ) {
                Text(
                    "${store.connectedIds().size} из 3",
                    color = palette.text2,
                    style = MaterialTheme.typography.labelSmall,
                    fontWeight = FontWeight.SemiBold,
                )
            }
            Spacer(Modifier.width(10.dp))
            Text(
                "Tishora не хранит пароли и играет только вашу музыку",
                color = palette.text3,
                style = MaterialTheme.typography.labelSmall,
            )
        }
        Spacer(Modifier.height(10.dp))
        Text(
            "Версия $APP_VERSION · Android",
            color = palette.text3,
            style = MaterialTheme.typography.labelSmall,
            modifier = Modifier.fillMaxWidth(),
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(22.dp))
    }
}
