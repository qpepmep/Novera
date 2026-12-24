package com.qpepmep.tishora.ui

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.qpepmep.tishora.AppViewModel
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.net.SpotifyAuth
import com.qpepmep.tishora.net.USER_AGENT
import com.qpepmep.tishora.net.VkApi
import com.qpepmep.tishora.net.dec
import kotlinx.coroutines.delay

@Composable
fun ProviderAuthSheet(
    provider: String,
    vm: AppViewModel,
    store: Store,
    onDismiss: () -> Unit,
) {
    when (provider) {
        "yandex" -> YandexAuthSheet(vm, onDismiss)
        "vk" -> VkAuthDialog(vm, onDismiss)
        "spotify" -> SpotifyAuthSheet(vm, store, onDismiss)
    }
}

@Composable
private fun SheetHeader(
    provider: String,
    title: String,
    subtitle: String,
    onClose: (() -> Unit)? = null,
) {
    val palette = LocalTishoraPalette.current
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
        ProviderLogo(provider, size = 44.dp)
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(title, color = palette.text, style = androidx.compose.material3.MaterialTheme.typography.titleLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(subtitle, color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall, maxLines = 2)
        }
        if (onClose != null) {
            IconButton(onClick = onClose, modifier = Modifier.size(36.dp)) {
                Icon(Icons.Rounded.Close, contentDescription = "Закрыть", tint = palette.text2, modifier = Modifier.size(22.dp))
            }
        }
    }
}

@Composable
private fun SuccessBlock(title: String, text: String) {
    val palette = LocalTishoraPalette.current
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 18.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = palette.accent, modifier = Modifier.size(48.dp))
        Spacer(Modifier.height(10.dp))
        Text(title, color = palette.text, style = androidx.compose.material3.MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        Spacer(Modifier.height(4.dp))
        Text(text, color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall, textAlign = TextAlign.Center)
    }
}

@Composable
private fun StepRow(number: Int, text: String) {
    val palette = LocalTishoraPalette.current
    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
        Box(
            modifier = Modifier
                .size(22.dp)
                .clip(RoundedCornerShape(50))
                .background(palette.accent.copy(alpha = 0.16f)),
            contentAlignment = Alignment.Center,
        ) {
            Text(number.toString(), color = palette.accent, style = androidx.compose.material3.MaterialTheme.typography.labelSmall, fontWeight = FontWeight.Bold)
        }
        Spacer(Modifier.width(9.dp))
        Text(text, color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall, modifier = Modifier.weight(1f))
    }
}

// ------------------------------------------------------------------ Яндекс

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun YandexAuthSheet(vm: AppViewModel, onDismiss: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val auth by vm.yandexAuth.collectAsStateWithLifecycle()
    val clipboard = LocalClipboardManager.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    LaunchedEffect(Unit) { vm.startYandexAuth() }
    DisposableEffect(Unit) {
        onDispose { vm.cancelYandexAuth() }
    }
    LaunchedEffect(auth.connected) {
        if (auth.connected) {
            delay(550)
            onDismiss()
        }
    }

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
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            SheetHeader("yandex", "Яндекс Музыка", "Вход по коду — пароль вводится только на сайте Яндекса")
            when {
                auth.connected -> {
                    SuccessBlock("Вход выполнен", "Токен сохранён. Синхронизируем библиотеку и включаем «Мою волну»…")
                }
                auth.starting -> {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 28.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp, modifier = Modifier.size(30.dp))
                        Spacer(Modifier.height(12.dp))
                        Text("Получаем код устройства…", color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodyMedium)
                    }
                }
                auth.error != null -> {
                    ErrorBanner(message = auth.error.orEmpty())
                    PrimaryButton(text = "Получить новый код", onClick = { vm.startYandexAuth() }, modifier = Modifier.fillMaxWidth())
                    SecondaryButton(text = "Закрыть", onClick = onDismiss, modifier = Modifier.fillMaxWidth())
                }
                else -> {
                    StepRow(1, "Нажмите «Открыть ya.ru/device» — страница Яндекса откроется в браузере.")
                    StepRow(2, "Введите код ниже и подтвердите вход под своим Яндекс ID.")
                    StepRow(3, "Вернитесь в Tishora: вход завершится автоматически, библиотека синхронизируется.")
                    Panel(color = palette.surface2, corner = 18.dp, contentPadding = androidx.compose.foundation.layout.PaddingValues(18.dp)) {
                        Text(
                            text = "Код для входа",
                            color = palette.text3,
                            style = androidx.compose.material3.MaterialTheme.typography.labelSmall,
                            modifier = Modifier.fillMaxWidth(),
                            textAlign = TextAlign.Center,
                        )
                        Spacer(Modifier.height(6.dp))
                        Text(
                            text = auth.code,
                            color = palette.accent,
                            style = androidx.compose.material3.MaterialTheme.typography.headlineMedium,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 6.sp,
                            modifier = Modifier.fillMaxWidth(),
                            textAlign = TextAlign.Center,
                        )
                        Spacer(Modifier.height(8.dp))
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.Center,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = "Скопировать код",
                                color = palette.text2,
                                style = androidx.compose.material3.MaterialTheme.typography.labelMedium,
                                modifier = Modifier
                                    .clip(RoundedCornerShape(8.dp))
                                    .clickable {
                                        clipboard.setText(AnnotatedString(auth.code))
                                        vm.showMessage("Код скопирован")
                                    }
                                    .padding(horizontal = 8.dp, vertical = 4.dp),
                            )
                            Icon(
                                Icons.Rounded.ContentCopy,
                                contentDescription = null,
                                tint = palette.text3,
                                modifier = Modifier.size(15.dp),
                            )
                        }
                    }
                    PrimaryButton(
                        text = "Открыть ya.ru/device",
                        onClick = { vm.openUrl(auth.url.ifBlank { "https://ya.ru/device" }) },
                        icon = Icons.Rounded.OpenInNew,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.Center,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CircularProgressIndicator(modifier = Modifier.size(15.dp), color = palette.accent, strokeWidth = 2.dp)
                        Spacer(Modifier.width(8.dp))
                        Text("Ждём подтверждения входа…", color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall)
                    }
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text(
                            text = "Получить новый код",
                            color = palette.accent,
                            style = androidx.compose.material3.MaterialTheme.typography.labelLarge,
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .clickable { vm.startYandexAuth() }
                                .padding(horizontal = 4.dp, vertical = 8.dp),
                        )
                        Text(
                            text = "Отмена",
                            color = palette.text2,
                            style = androidx.compose.material3.MaterialTheme.typography.labelLarge,
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .clickable { vm.cancelYandexAuth(); onDismiss() }
                                .padding(horizontal = 4.dp, vertical = 8.dp),
                        )
                    }
                    Text(
                        text = "Код действует около 5 минут. Tishora не видит ваш пароль и не запрашивает его.",
                        color = palette.text3,
                        style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
}

// ------------------------------------------------------------------ VK

@SuppressLint("SetJavaScriptEnabled")
@Composable
private fun VkAuthDialog(vm: AppViewModel, onDismiss: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val auth by vm.vkAuth.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    var manual by rememberSaveable { mutableStateOf("") }
    var manualOpen by rememberSaveable { mutableStateOf(false) }
    var webError by remember { mutableStateOf<String?>(null) }
    var webView by remember { mutableStateOf<WebView?>(null) }
    var reloadKey by remember { mutableIntStateOf(0) }

    LaunchedEffect(Unit) { vm.clearVkAuth() }
    LaunchedEffect(auth.connected) {
        if (auth.connected) {
            delay(200)
            onDismiss()
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(palette.bg)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .imePadding()
                .padding(horizontal = 14.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CircleIconButton(
                    icon = Icons.Rounded.ArrowBack,
                    contentDescription = "Назад",
                    onClick = onDismiss,
                    background = palette.surface2,
                    bordered = true,
                )
                Spacer(Modifier.width(10.dp))
                Column(Modifier.weight(1f)) {
                    Text("Вход в VK Музыку", color = palette.text, style = androidx.compose.material3.MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text("OAuth VK · доступ к аудио", color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.labelSmall, maxLines = 1)
                }
                CircleIconButton(
                    icon = Icons.Rounded.Refresh,
                    contentDescription = "Обновить страницу",
                    onClick = {
                        webError = null
                        webView?.reload()
                    },
                    background = palette.surface2,
                    bordered = true,
                    iconSize = 20.dp,
                )
                Spacer(Modifier.width(6.dp))
                CircleIconButton(
                    icon = Icons.Rounded.OpenInNew,
                    contentDescription = "Открыть в браузере",
                    onClick = { vm.openUrl(VkApi.AUTH_URL) },
                    background = palette.surface2,
                    bordered = true,
                    iconSize = 20.dp,
                )
            }

            if (webError != null) {
                ErrorBanner(
                    message = "Не удалось загрузить страницу VK: $webError. Проверьте интернет или войдите вручную.",
                    modifier = Modifier.padding(bottom = 8.dp),
                    actionLabel = "Вставить токен вручную",
                    onAction = { manualOpen = true },
                )
            }
            if (auth.error != null) {
                ErrorBanner(
                    message = auth.error.orEmpty(),
                    modifier = Modifier.padding(bottom = 8.dp),
                    onDismiss = { vm.clearVkAuth() },
                )
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .clip(RoundedCornerShape(18.dp))
                    .background(Color.White)
                    .border(1.dp, palette.border, RoundedCornerShape(18.dp)),
            ) {
                AndroidView(
                    modifier = Modifier.fillMaxSize(),
                    factory = { ctx ->
                        WebView(ctx).apply wv@ {
                            settings.javaScriptEnabled = true
                            settings.domStorageEnabled = true
                            settings.useWideViewPort = true
                            settings.loadWithOverviewMode = true
                            settings.userAgentString = USER_AGENT
                            CookieManager.getInstance().apply {
                                setAcceptCookie(true)
                                setAcceptThirdPartyCookies(this@wv, true)
                            }
                            webChromeClient = WebChromeClient()
                            webViewClient = object : WebViewClient() {
                                private fun handle(target: String?): Boolean {
                                    if (target.isNullOrEmpty()) return false
                                    val callback = target.startsWith("https://oauth.vk.ru/blank.html") ||
                                        target.startsWith("https://oauth.vk.com/blank.html") ||
                                        target.contains("access_token=")
                                    if (!callback) return false
                                    if (target.contains("access_token=")) {
                                        vm.connectVk(target)
                                        return true
                                    }
                                    if (target.contains("error=") || target.contains("error_description=")) {
                                        val fragment = target.substringAfter('#', "").ifEmpty { target.substringAfter('?', "") }
                                        val params = fragment.split('&').mapNotNull { pair ->
                                            val idx = pair.indexOf('=')
                                            if (idx > 0) dec(pair.substring(0, idx)) to dec(pair.substring(idx + 1)) else null
                                        }.toMap()
                                        val reason = params["error_description"] ?: params["error"] ?: "вход отклонён"
                                        vm.showMessage("VK не завершил вход: $reason")
                                        return true
                                    }
                                    return false
                                }

                                override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                                    return handle(request?.url?.toString())
                                }

                                @Deprecated("Deprecated in Java")
                                override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean {
                                    return handle(url)
                                }

                                override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                                    super.onPageStarted(view, url, favicon)
                                    if (handle(url)) {
                                        view?.stopLoading()
                                    }
                                }

                                override fun onReceivedError(view: WebView?, request: WebResourceRequest?, error: WebResourceError?) {
                                    super.onReceivedError(view, request, error)
                                    if (request?.isForMainFrame == true) {
                                        webError = error?.description?.toString() ?: "ошибка сети"
                                    }
                                }
                            }
                            webView = this
                            loadUrl(VkApi.AUTH_URL)
                        }
                    },
                    update = { view ->
                        // Перезагрузка по кнопке handled через reload() у сохранённого WebView.
                        if (webView !== view) webView = view
                    },
                    onRelease = { view ->
                        try {
                            view.stopLoading()
                            view.destroy()
                        } catch (_: Exception) {
                        }
                        if (webView === view) webView = null
                    },
                )
            }
            Spacer(Modifier.height(8.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .clickable { manualOpen = !manualOpen }
                    .padding(horizontal = 6.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = if (manualOpen) "Вставить ссылку или токен" else "Уже есть токен или ссылка?",
                    color = palette.text2,
                    style = androidx.compose.material3.MaterialTheme.typography.labelLarge,
                    modifier = Modifier.weight(1f),
                )
                Icon(
                    imageVector = if (manualOpen) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                    contentDescription = null,
                    tint = palette.text3,
                    modifier = Modifier.size(20.dp),
                )
            }
            if (manualOpen) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedTextField(
                        value = manual,
                        onValueChange = { manual = it },
                        modifier = Modifier.fillMaxWidth(),
                        placeholder = {
                            Text("https://oauth.vk.ru/blank.html#access_token=… или vk1.…", maxLines = 2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall)
                        },
                        textStyle = androidx.compose.material3.MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                        shape = RoundedCornerShape(14.dp),
                        maxLines = 3,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Done),
                        colors = OutlinedTextFieldDefaults.colors(
                            focusedBorderColor = palette.accent,
                            unfocusedBorderColor = palette.borderStrong,
                            focusedContainerColor = palette.surface,
                            unfocusedContainerColor = palette.surface,
                            cursorColor = palette.accent,
                            focusedTextColor = palette.text,
                            unfocusedTextColor = palette.text,
                            focusedPlaceholderColor = palette.text3,
                            unfocusedPlaceholderColor = palette.text3,
                        ),
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        PrimaryButton(
                            text = "Подключить",
                            onClick = { vm.connectVk(manual) },
                            modifier = Modifier.weight(1f),
                            loading = auth.busy,
                            compact = true,
                        )
                        SecondaryButton(
                            text = "Вставить",
                            onClick = {
                                val pasted = clipboard.getText()?.text?.trim().orEmpty()
                                if (pasted.isNotEmpty()) manual = pasted else vm.showMessage("Буфер обмена пуст")
                            },
                            compact = true,
                        )
                    }
                    Text(
                        text = "Скопируйте адрес страницы после входа VK (oauth.vk.ru/blank.html#access_token=…) или вставьте токен. Tishora сама найдёт токен в ссылке.",
                        color = palette.text3,
                        style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
}

// ------------------------------------------------------------------ Spotify

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SpotifyAuthSheet(vm: AppViewModel, store: Store, onDismiss: () -> Unit) {
    val palette = LocalTishoraPalette.current
    val auth by vm.spotifyAuth.collectAsStateWithLifecycle()
    val clipboard = LocalClipboardManager.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var clientId by rememberSaveable { mutableStateOf(store.providers.spotify.clientId) }
    val latestClientId by rememberUpdatedState(clientId)

    DisposableEffect(Unit) {
        onDispose {
            vm.cancelSpotifyAuth()
            vm.setSpotifyClientId(latestClientId)
        }
    }
    LaunchedEffect(auth.connected) {
        if (auth.connected) {
            delay(600)
            onDismiss()
        }
    }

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
            verticalArrangement = Arrangement.spacedBy(11.dp),
        ) {
            SheetHeader("spotify", "Spotify", "Вход по PKCE · нужен свой Client ID приложения")
            when {
                auth.connected -> {
                    SuccessBlock("Вход выполнен", "Токены сохранены. Синхронизируем лайки и плейлисты…")
                }
                else -> {
                    Panel(color = palette.surface2, corner = 16.dp, contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
                        Text(
                            text = "Spotify разрешает Web API только владельцу приложения с подпиской Spotify Premium, а остальные аккаунты нужно добавить в User Management (до 5 человек). Вход и продление токена работают и без этого.",
                            color = palette.text2,
                            style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                        )
                    }
                    StepRow(1, "Создайте приложение в Spotify Developer Dashboard (Create app).")
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(14.dp))
                            .background(palette.surface2)
                            .border(1.dp, palette.border, RoundedCornerShape(14.dp))
                            .padding(start = 12.dp, end = 4.dp, top = 8.dp, bottom = 8.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Column(Modifier.weight(1f)) {
                                Text("2. Добавьте Redirect URI", color = palette.text2, style = androidx.compose.material3.MaterialTheme.typography.bodySmall)
                                Spacer(Modifier.height(3.dp))
                                Text(
                                    text = SpotifyAuth.DEFAULT_REDIRECT_URI,
                                    color = palette.accent,
                                    style = androidx.compose.material3.MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                                )
                            }
                            IconButton(
                                onClick = {
                                    clipboard.setText(AnnotatedString(SpotifyAuth.DEFAULT_REDIRECT_URI))
                                    vm.showMessage("Redirect URI скопирован")
                                },
                                modifier = Modifier.size(36.dp),
                            ) {
                                Icon(Icons.Rounded.ContentCopy, contentDescription = "Скопировать Redirect URI", tint = palette.text2, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                    StepRow(3, "Скопируйте Client ID приложения и вставьте его сюда. Затем нажмите «Войти через Spotify».")
                    OutlinedTextField(
                        value = clientId,
                        onValueChange = { if (!auth.busy) clientId = it },
                        modifier = Modifier.fillMaxWidth(),
                        enabled = !auth.busy,
                        singleLine = true,
                        label = { Text("Client ID") },
                        placeholder = { Text("Например, 1a2b3c4d5e6f…") },
                        shape = RoundedCornerShape(14.dp),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Ascii, imeAction = ImeAction.Done),
                        colors = OutlinedTextFieldDefaults.colors(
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
                        ),
                    )
                    if (auth.error != null) {
                        ErrorBanner(message = auth.error.orEmpty())
                    }
                    PrimaryButton(
                        text = if (auth.busy) "Ожидаем подтверждение…" else "Войти через Spotify",
                        onClick = { vm.startSpotifyAuth(clientId) },
                        modifier = Modifier.fillMaxWidth(),
                        loading = auth.busy,
                        icon = Icons.Rounded.OpenInNew,
                    )
                    if (auth.busy) {
                        SecondaryButton(
                            text = "Отменить вход",
                            onClick = { vm.cancelSpotifyAuth() },
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Text(
                            text = "Откройте браузер, войдите в Spotify и разрешите доступ. После возврата на localhost вход завершится автоматически — просто вернитесь в Tishora.",
                            color = palette.text2,
                            style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                        )
                    } else {
                        Text(
                            text = "Откроется браузер. После входа Tishora импортирует лайки и плейлисты. Воспроизводятся только 30-секундные превью, которые отдаёт Spotify; полные треки открываются в приложении Spotify.",
                            color = palette.text3,
                            style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }
        }
    }
}
