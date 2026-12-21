<div align="center">

# Novera — sound in motion

**Премиальный музыкальный плеер для Windows и браузера:** живые анимированные темы, синхронизированные тексты, эквалайзер, визуализатор и интеграции с Яндекс Музыкой, Spotify и SoundCloud.

[![Веб-версия](https://img.shields.io/badge/Открыть_веб--версию-qpepmep.github.io%2FNovera-3ef0c2?style=for-the-badge&logo=googlechrome&logoColor=white)](https://qpepmep.github.io/Novera/)
[![Скачать Novera.exe](https://img.shields.io/badge/Скачать_Novera.exe-Windows_10%2F11-ffcc00?style=for-the-badge&logo=windows&logoColor=black)](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)

[Веб-версия](https://qpepmep.github.io/Novera/) · [Скачать для Windows](https://github.com/qpepmep/Novera/releases/latest) · [Яндекс Музыка](#яндекс-музыка-вход-по-коду-и-воспроизведение) · [CORS-прокси](#cors-прокси-для-веб-версии)

</div>

![Главная страница Novera](screenshots/home-1440.jpg)

## Что умеет

- **8 оригинальных треков** — синтезированы специально для Novera, лежат в репозитории вместе с обложками. Работают полностью офлайн и всегда доступны.
- **8 анимированных тем** — Aurora, Nebula, Neon, Vinyl, Sakura, Cyber, Sunset, Minimal. Темы меняют не только цвета, но и фон, свечение, винил и анимацию; есть Студия тем с живым предпросмотром и созданием своих тем.
- **Полноценный плеер** — очередь, перемешивание, повтор, громкость, кроссфейд, таймер сна, скорость, эквалайзер с пресетами, визуализатор, избранное, недавно прослушанное.
- **Синхронизированные тексты** песен, полноэкранный режим «Сейчас играет», мини-плеер и адаптивная вёрстка для узких окон.
- **Библиотека** — свои плейлисты, лайки, локальные MP3-файлы (импорт с устройства, хранение в IndexedDB), история.
- **Поиск и командная палитра** (`Ctrl+K`) — быстрый переход по разделам, трекам и действиям.
- **Интеграции**: Яндекс Музыка (вход через Яндекс ID по коду и воспроизведение треков), Spotify (OAuth PKCE), SoundCloud, а также демо-каталог.
- **Горячие клавиши**, контекстные меню, профиль, настройки, уведомления.

| Тема Neon | Текст песни |
| --- | --- |
| ![Тема Neon](screenshots/theme-neon.jpg) | ![Текст песни](screenshots/drawer-lyrics.jpg) |

| Тема Sakura | Сейчас играет |
| --- | --- |
| ![Тема Sakura](screenshots/theme-sakura.jpg) | ![Сейчас играет](screenshots/nowplaying.jpg) |

## Скачать и запустить

### Windows: `Novera.exe`

1. Скачайте [**Novera.exe**](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe) (~30 МБ).
2. Запустите файл. Это портативное приложение: установка не нужна, рядом ничего не создаётся.
3. При первом запуске Windows SmartScreen может предупредить, что издатель не указан (файл не подписан сертификатом) — нажмите **«Подробнее» → «Выполнить в любом случае»**.

Как это работает: `Novera.exe` — это Python-оболочка (`launcher.py`), упакованная PyInstaller. Она поднимает локальный сервер на `http://127.0.0.1:47317/` (с поддержкой HTTP Range для перемотки аудио и встроенным CORS-прокси) и открывает интерфейс в нативном окне через WebView2 (Microsoft Edge WebView2 Runtime уже есть в Windows 10/11). Повторный запуск той же версии не открывает второе окно, а показывает уже работающее; если в памяти осталась старая версия, новая сборка откроется на следующем свободном порту со своим окном.

### Веб-версия

Откройте **[qpepmep.github.io/Novera](https://qpepmep.github.io/Novera/)** — та же Novera прямо в браузере. Сайт раздаётся GitHub Pages из папки [`docs/`](docs/) ветки `main` и обновляется автоматически после каждого пуша.

## Интеграции

Все токены и ключи хранятся только в локальном хранилище браузера/WebView2 на вашем устройстве и отправляются только в API самих сервисов.

### Демо-каталог

Novera Local — 8 треков, работают всегда и без интернета.

### Яндекс Музыка: вход по коду и воспроизведение

Novera входит в Яндекс Музыку по **OAuth Device Flow** (как на ТВ-приставках): вы нажимаете «Войти через Яндекс», Novera показывает код и открывает `ya.ru/device`, вы вводите код на сайте Яндекса и подтверждаете вход. Пароль вводится только на сайте Яндекса — Novera его не видит. Вставлять токен вручную не нужно (ручной токен остался запасным вариантом в разделе «Ручной токен и прокси»).

Почему так, а не через «обычное» OAuth-приложение с oauth.yandex.ru: токены сторонних приложений Яндекс ID API Яндекс Музыки не принимает (аккаунт возвращается анонимным, `/account/status` без `uid`, поиск и плейлисты — `401`). Поэтому используется Device Flow с публичными ключами официального клиента Яндекс Музыки — теми же, что в открытых клиентах (MarshalX/yandex-music-token, yamu и др.).

Вход выполняется за несколько секунд:

1. Откройте **Сервисы и интеграции → Яндекс Музыка**.
2. Нажмите **«Войти через Яндекс»** — откроется окно с кодом (например, `iarucnra`) и страница `ya.ru/device` в браузере.
3. Введите код на `ya.ru/device` и подтвердите вход под своим Яндекс ID.
4. Novera сама заметит подтверждение, получит токен и синхронизирует аккаунт, плейлисты и треки. Код действует 5 минут; если истёк — нажмите «Получить новый код».

Что происходит под капотом:

- `POST https://oauth.yandex.ru/device/code` (`client_id`, `device_id`, `device_name=Novera`) возвращает `device_code`, `user_code`, `verification_url` и интервал опроса;
- Novera опрашивает `POST https://oauth.yandex.ru/token` (`grant_type=device_code`, `code`, `client_id`, `client_secret`), пока Яндекс не вернёт токен; ответы `authorization_pending` / `slow_down` / `expired_token` / `access_denied` обрабатываются, а при закрытии окна опрос останавливается;
- токен, `refresh_token` и срок действия сохраняются только в локальном хранилище; при истечении выполняется `grant_type=refresh_token`;
- старые токены, полученные через собственное OAuth-приложение (вход по PKCE в версиях до 1.0.0), при запуске автоматически отбрасываются: API Музыки их не принимает, поэтому нужно войти заново по коду.

Воспроизведение треков Яндекс Музыки:

- перед стартом трека Novera запрашивает `GET /tracks/{id}/download-info` (с `Authorization: OAuth <токен>` и заголовком мобильного клиента `X-Yandex-Music-Client`) и выбирает лучший MP3 без пометки `preview` (обычно 320 кбит/с);
- по `downloadInfoUrl` (`storage.mds.yandex.net` и другие хосты `*.yandex.net`, без передачи токена) загружается JSON/XML с полями `host`, `path`, `ts`, `s`, из которых вычисляется подпись `md5('XGRlBW9FXlekgbPrRHuSiA' + path[1:] + s)` и собирается прямая ссылка `https://{host}/get-mp3/{sign}/{ts}{path}`;
- ссылка живёт в памяти трека 10 минут и затем получается заново; `<audio>` играет поток напрямую с CDN Яндекса (без CORS-заголовков, как и SoundCloud);
- если Яндекс отдаёт только предпросмотр (`preview: true`), трек всё равно играет, а Novera предупреждает, что полная версия доступна с подпиской Яндекс Плюс; если поток не получен — показывается причина (VPN/451, истёкший токен, нет подписки) и кнопка «Открыть» в Яндекс Музыке.

> **CORS.** `api.music.yandex.net` не отдаёт CORS-заголовки, поэтому браузер не может обращаться к нему напрямую с чужого домена. В `Novera.exe` запросы к API и к `downloadInfoUrl` идут через встроенный локальный прокси (`http://127.0.0.1:47317/__novera/proxy?url=…`, разрешены `api.music.yandex.net`, `api-v2.soundcloud.com`, `api.spotify.com` и `*.yandex.net`) — там вход, синхронизация и воспроизведение работают сразу. В веб-версии на GitHub Pages укажите свой CORS-прокси в карточке интеграции — готовый воркер лежит в [`server/cloudflare-worker`](server/cloudflare-worker). Без прокси сайт покажет ошибку CORS.

> **VPN и HTTP 451.** Если включён VPN с зарубежным сервером (например, Германия или ЕС), API Яндекс Музыки отвечает `451 Unavailable For Legal Reasons` — поиск, синхронизация и воспроизведение не работают. Отключите VPN для Novera или выберите российский сервер: Novera покажет понятное сообщение вместо пустого списка.

> API Яндекс Музыки неофициальный. Novera импортирует метаданные, плейлисты и поиск и воспроизводит треки по прямым ссылкам, которые отдаёт сам Яндекс; без подписки Яндекс Плюс часть треков может быть доступна только как 30-секундный предпросмотр. Кнопка «Открыть в сервисе» остаётся запасным вариантом.

### Spotify

1. Создайте приложение в [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Добавьте Redirect URI: `http://127.0.0.1:47317/` (exe) и/или `https://qpepmep.github.io/Novera/` (сайт).
3. Вставьте Client ID в карточку Spotify и нажмите «Войти и подключить». Используется OAuth PKCE; при необходимости можно вставить access token вручную.

### SoundCloud

Нужен `client_id` приложения SoundCloud (создаётся на [developers.soundcloud.com](https://developers.soundcloud.com/)). Если API блокирует запросы из браузера (CORS), укажите прокси — на сайте это воркер из `server/cloudflare-worker`, в exe прокси уже встроен.

## CORS-прокси для веб-версии

Воркер [`server/cloudflare-worker/worker.js`](server/cloudflare-worker/worker.js) проксирует `GET`-запросы к `api.music.yandex.net`, `api-v2.soundcloud.com`, `api.spotify.com` и `*.yandex.net` (XML/JSON `downloadInfoUrl` для потоков Яндекс Музыки), пробрасывая `Authorization` (только API-хостам) и `Accept-Language`.

Деплой без CLI: [dash.cloudflare.com](https://dash.cloudflare.com) → **Workers & Pages** → **Create Worker** → вставить `worker.js` → **Deploy**. Полученный адрес `https://novera-proxy.<поддомен>.workers.dev` вставьте в поле **«CORS-прокси»** в карточке Яндекс Музыки (или SoundCloud) на сайте. Подробнее — в [server/cloudflare-worker/README.md](server/cloudflare-worker/README.md).

## Структура репозитория

```
docs/                      веб-приложение (раздаётся GitHub Pages из ветки main)
  index.html
  css/                     style.css, views.css, overlays.css, modals.css
  js/                      core, data, catalog, lyrics, audio, player, visualizer,
                           background, providers, ui, views, ui-modals, app
  assets/                  8 MP3-треков, 8 SVG-обложек, логотип, иконка
launcher.py                настольная оболочка: локальный сервер + Range + CORS-прокси + WebView2
Novera.spec                конфигурация PyInstaller (onefile, без консоли)
icon.ico                   иконка приложения
build.ps1                  сборка dist\Novera.exe
server/cloudflare-worker/  CORS-прокси для веб-версии (Cloudflare Worker)
tools/                     генераторы ассетов, dev-сервер и UI-тесты (Playwright)
screenshots/               скриншоты для README
```

Приложение написано на «чистом» JavaScript (классические скрипты без сборщика), CSS и Canvas/Web Audio API. Внешних шрифтов и CDN нет — всё работает офлайн.

## Разработка

```powershell
# 1) Только веб-версия (статика из docs/, без встроенного прокси)
python tools/serve.py                  # http://127.0.0.1:4173/

# 2) Полноценный локальный запуск: сервер 127.0.0.1:47317 + прокси + окно WebView2
python -m pip install -r requirements-build.txt
python launcher.py                     # нативное окно
python launcher.py --browser           # сервер + системный браузер
python launcher.py --debug             # с DevTools
python launcher.py --no-window         # только сервер (для отладки)

# 3) Сборка exe
.\build.ps1                            # dist\Novera.exe (~30 МБ)

# 4) UI-тесты (нужны Google Chrome и playwright: pip install playwright pillow)
$env:NOVERA_URL = 'http://127.0.0.1:4173/'
python tools/uitest.py all             # views, playback, drawers, modals, themes, misc, flows, oauth
python tools/smoke_live.py             # проверка опубликованной веб-версии на GitHub Pages
```

Сценарий `oauth` в `tools/uitest.py` проверяет вход через Яндекс ID без реального Яндекса: перехватывает `oauth.yandex.ru/device/code`, `oauth.yandex.ru/token`, `api.music.yandex.net` и `*.yandex.net`, проверяет окно с кодом, опрос `authorization_pending` → токен, синхронизацию, воспроизведение трека (`download-info` → JSON/XML → подписанная ссылка `get-mp3` → звук в `<audio>`), обновление токена, отключение, миграцию старого PKCE-токена и ошибки (HTTP 451, CORS/анонимный токен, `expired_token`, `access_denied`, отмена).

`tools/uitest_webview.py` проверяет уже собранный `Novera.exe` через CDP:

```powershell
$env:NOVERA_REMOTE_DEBUG = '9333'
Start-Process .\dist\Novera.exe
python tools/uitest_webview.py
```

### Как выпустить новую версию

```powershell
# изменения в docs/ попадают на сайт автоматически после push в main
git add -A; git commit -m "…"; git push

# exe — вручную прикладываем к GitHub Release
.\build.ps1
gh release create v1.0.1 dist\Novera.exe --title "Novera 1.0.1" --notes "Что нового"
```

## Технологии

- Vanilla JS (ES2020), CSS custom properties, Canvas 2D, Web Audio API, IndexedDB.
- Python 3.13, [pywebview](https://pywebview.flowrl.com/) 6.x + Edge WebView2, PyInstaller 6.x (onefile).
- GitHub Pages (папка `docs/`), GitHub Releases (ассеты), Cloudflare Workers (опциональный CORS-прокси для сайта).
- Тесты: Playwright (Chromium/Chrome) + CDP-скриншоты.

## Лицензия и правовая информация

Код и контент репозитория распространяются по лицензии [MIT](LICENSE). Демо-треки и обложки синтезированы специально для Novera. Spotify, Яндекс Музыка и SoundCloud — товарные знаки соответствующих правообладателей; Novera не аффилирована с ними, использует публичные (для Яндекса и SoundCloud — неофициальные) API и не хранит медиатеку сервисов.

---

**English (short):** Novera is a premium Russian-language music player available as a [web app](https://qpepmep.github.io/Novera/) and a portable Windows executable ([Novera.exe](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)). It ships with 8 originally synthesized tracks, 8 animated themes, synchronized lyrics, an equalizer, a visualizer, local file import and integrations with Yandex Music (OAuth device-code login via Yandex ID), Spotify and SoundCloud. Sources live in [`docs/`](docs/); build with `.\build.ps1` (see [requirements-build.txt](requirements-build.txt)).
