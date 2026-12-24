package com.qpepmep.tishora.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.material.icons.rounded.NewReleases
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.qpepmep.tishora.data.APP_VERSION

@Composable
fun VersionsScreen(
    onBack: () -> Unit,
    onOpenReleases: () -> Unit,
) {
    val palette = LocalTishoraPalette.current
    Column(modifier = Modifier.fillMaxSize()) {
        PageHeader(
            title = "Что нового",
            eyebrow = "История версий Tishora",
            subtitle = "Версия $APP_VERSION: коротко о том, что изменилось в Tishora",
            onBack = onBack,
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 14.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Panel(
                modifier = Modifier.fillMaxWidth(),
                color = palette.accent.copy(alpha = 0.10f),
                borderColor = palette.accent.copy(alpha = 0.40f),
                corner = 18.dp,
                contentPadding = PaddingValues(15.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(RoundedCornerShape(13.dp))
                            .background(palette.accent.copy(alpha = 0.16f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.NewReleases, contentDescription = null, tint = palette.accent, modifier = Modifier.size(22.dp))
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text("Выпуски Tishora", color = palette.text, style = MaterialTheme.typography.titleMedium)
                        Spacer(Modifier.height(2.dp))
                        Text(
                            "Новые версии публикуются на GitHub. Скачайте свежий APK на странице выпусков.",
                            color = palette.text2,
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    Spacer(Modifier.width(8.dp))
                    SecondaryButton(
                        text = "Открыть",
                        onClick = onOpenReleases,
                        icon = Icons.Rounded.OpenInNew,
                        compact = true,
                    )
                }
            }

            for (release in CHANGELOG) {
                ReleaseCard(release = release, current = release.version == APP_VERSION)
            }

            Text(
                "Tishora · тихая музыка каждый день",
                color = palette.text3,
                style = MaterialTheme.typography.labelSmall,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp),
                textAlign = androidx.compose.ui.text.style.TextAlign.Center,
            )
        }
    }
}

@Composable
private fun ReleaseCard(release: ReleaseNote, current: Boolean) {
    val palette = LocalTishoraPalette.current
    Panel(
        modifier = Modifier.fillMaxWidth(),
        borderColor = if (current) palette.accent.copy(alpha = 0.45f) else palette.border,
        corner = 18.dp,
        contentPadding = PaddingValues(17.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = release.version,
                color = palette.text,
                style = MaterialTheme.typography.titleLarge,
                fontWeight = FontWeight.Bold,
            )
            if (current) {
                Spacer(Modifier.width(8.dp))
                CurrentPill()
            }
            Spacer(Modifier.weight(1f))
            Text(
                text = release.date,
                color = palette.text3,
                style = MaterialTheme.typography.labelSmall,
                maxLines = 1,
            )
        }
        Spacer(Modifier.height(5.dp))
        Text(
            text = release.title,
            color = palette.accent,
            style = MaterialTheme.typography.titleSmall,
        )
        Spacer(Modifier.height(6.dp))
        Text(
            text = release.summary,
            color = palette.text2,
            style = MaterialTheme.typography.bodySmall,
        )
        Spacer(Modifier.height(9.dp))
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            for (change in release.changes) {
                Row(verticalAlignment = Alignment.Top) {
                    Box(
                        modifier = Modifier
                            .padding(top = 6.dp, start = 2.dp)
                            .size(5.dp)
                            .clip(CircleShape)
                            .background(palette.accent),
                    )
                    Spacer(Modifier.width(10.dp))
                    Text(
                        text = change,
                        color = palette.text2,
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

@Composable
private fun CurrentPill() {
    val palette = LocalTishoraPalette.current
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(palette.accent.copy(alpha = 0.15f))
            .border(1.dp, palette.accent.copy(alpha = 0.35f), RoundedCornerShape(50))
            .padding(horizontal = 8.dp, vertical = 3.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = palette.accent, modifier = Modifier.size(12.dp))
        Spacer(Modifier.width(4.dp))
        Text("Сейчас", color = palette.accent, style = MaterialTheme.typography.labelSmall, fontWeight = FontWeight.SemiBold)
    }
}
