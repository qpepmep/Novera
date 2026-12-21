<div align="center">

# Novera — sound in motion

**Премиальный музыкальный плеер для Windows и браузера:** живые анимированные темы, синхронизированные тексты, эквалайзер, визуализатор и интеграции с Яндекс Музыкой, Spotify и SoundCloud.

[![Веб-версия](https://img.shields.io/badge/Открыть_веб--версию-qpepmep.github.io%2FNovera-3ef0c2?style=for-the-badge&logo=googlechrome&logoColor=white)](https://qpepmep.github.io/Novera/)
[![Скачать Novera.exe](https://img.shields.io/badge/Скачать_Novera.exe-Windows_10%2F11-ffcc00?style=for-the-badge&logo=windows&logoColor=black)](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)

[Веб-версия](https://qpepmep.github.io/Novera/) · [Скачать для Windows](https://github.com/qpepmep/Novera/releases/latest) · [Яндекс OAuth](#яндекс-музыка-вход-через-яндекс-id) · [CORS-прокси](#cors-прокси-для-веб-версии)

</div>

![Главная страница Novera](screenshots/home-1440.jpg)

## Что умеет

- **8 оригинальных треков** — синтезированы специально для Novera, лежат в репозитории вместе с обложками. Работают полностью офлайн и всегда доступны.
- **8 анимированных тем** — Aurora, Nebula, Neon, Vinyl, Sakura, Cyber, Sunset, Minimal. Темы меняют не только цвета, но и фон, свечение, винил и анимацию; есть Студия тем с живым предпросмотром и созданием своих тем.
- **Полноценный плеер** — очередь, перемешивание, повтор, громкость, кроссфейд, таймер сна, скорость, эквалайзер с пресетами, визуализатор, избранное, недавно прослушанное.
- **Синхронизированные тексты** песен, полноэкранный режим «Сейчас играет», мини-плеер и адаптивная вёрстка для узких окон.
- **Библиотека** — свои плейлисты, лайки, локальные MP3-файлы (импорт с устройства, хранение в IndexedDB), история.
- **Поиск и командная палитра** (`Ctrl+K`) — быстрый переход по разделам, трекам и действиям.
- **Интеграции**: Яндекс Музыка (вход через Яндекс ID), Spotify (OAuth PKCE), SoundCloud, а также демо-каталог.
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

Как это работает: `Novera.exe` — это Python-оболочка (`launcher.py`), упакованная PyInstaller. Она поднимает локальный сервер на `http://127.0.0.1:47317/` (с поддержкой HTTP Range для перемотки аудио и встроенным CORS-прокси) и открывает интерфейс в нативном окне через WebView2 (Microsoft Edge WebView2 Runtime уже есть в Windows 10/11). Повторный запуск не открывает второе окно, а показывает уже работающее.

### Веб-версия

Откройте **[qpepmep.github.io/Novera](https://qpepmep.github.io/Novera/)** — та же Novera прямо в браузере. Сайт раздаётся GitHub Pages из папки [`docs/`](docs/) ветки `main` и обновляется автоматически после каждого пуша.

## Интеграции

Все токены и ключи хранятся только в локальном хранилище браузера/WebView2 на вашем устройстве и отправляются только в API самих сервисов.

### Демо-каталог

Novera Local — 8 треков, работают всегда и без интернета.

### Яндекс Музыка: вход через Яндекс ID

Novera входит в Яндекс Музыку по **OAuth 2.0 Authorization Code + PKCE** — как обычный сайт: вы нажимаете «Войти через Яндекс», входите или регистрируете Яндекс ID и возвращаетесь в Novera. Вставлять токен вручную не нужно (ручной токен остался запасным вариантом в разделе «Ручной токен и прокси»).

В Novera уже встроен Client ID приложения Novera (`194391ed8f5644169fa04d21e50e4a29` — это не секрет, он передаётся в URL), поэтому поле **Client ID** в карточке заполнено автоматически: достаточно нажать **«Войти через Яндекс»**. Для этого приложения на oauth.yandex.ru зарегистрированы Redirect URI:

- `http://127.0.0.1:47317/` — для приложения `Novera.exe`;
- `https://qpepmep.github.io/Novera/` — для веб-версии.

Вход выполняется за несколько секунд:

1. Откройте **Сервисы и интеграции → Яндекс Музыка**.
2. Нажмите **«Войти через Яндекс»** — откроется страница Яндекс ID.
3. Войдите в свой Яндекс ID (или зарегистрируйтесь) и разрешите доступ.
4. Яндекс вернёт вас на страницу интеграций: Novera получит токен и синхронизирует аккаунт, плейлисты и треки.

<details>
<summary>Своё приложение OAuth (если хотите использовать собственный Client ID)</summary>

1. Откройте [oauth.yandex.ru](https://oauth.yandex.ru/) → **Создать приложение** → выберите **«Для авторизации пользователей»** (не «Для доступа к API или отладке»).
2. На шаге **Платформы приложения** включите **«Веб-сервисы»** и добавьте Redirect URI `http://127.0.0.1:47317/` и/или `https://qpepmep.github.io/Novera/`. На шаге «Права доступа» отметьте хотя бы одно базовое право (например, «Доступ к логину, имени и фамилии, полу»). Специальные права Музыки не нужны.
3. Скопируйте **Client ID** из свойств приложения (Client Secret **не нужен**: используется PKCE).
4. Вставьте Client ID в поле карточки Яндекс Музыки — он переопределит встроенный.

</details>

Что происходит под капотом:

- перед редиректом генерируются `code_verifier` (64 случайных байта) и `code_challenge = BASE64URL(SHA-256(verifier))`, а также случайный `state`;
- редирект идёт на `https://oauth.yandex.ru/authorize` с `response_type=code`, `client_id`, `redirect_uri`, `state`, `code_challenge`, `code_challenge_method=S256`;
- на `https://oauth.yandex.ru/token` отправляется `POST` с `grant_type=authorization_code`, `code`, `client_id`, `code_verifier` — без `client_secret`;
- при истечении токена выполняется попытка `grant_type=refresh_token`; если Яндекс отклонит обновление, Novera попросит войти заново;
- `state` проверяется, а `code_verifier` и токены никуда не пересылаются, кроме `oauth.yandex.ru`.

> **CORS.** `api.music.yandex.net` не отдаёт CORS-заголовки, поэтому браузер не может обращаться к нему напрямую с чужого домена. В `Novera.exe` запросы к API идут через встроенный локальный прокси (`http://127.0.0.1:47317/__novera/proxy?url=…`) — там вход и синхронизация работают сразу. В веб-версии на GitHub Pages укажите свой CORS-прокси в карточке интеграции — готовый воркер лежит в [`server/cloudflare-worker`](server/cloudflare-worker).

> API Яндекс Музыки неофициальный. Novera импортирует метаданные, плейлисты и поиск, а прослушивание открывает в Яндекс Музыке.

### Spotify

1. Создайте приложение в [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Добавьте Redirect URI: `http://127.0.0.1:47317/` (exe) и/или `https://qpepmep.github.io/Novera/` (сайт).
3. Вставьте Client ID в карточку Spotify и нажмите «Войти и подключить». Используется OAuth PKCE; при необходимости можно вставить access token вручную.

### SoundCloud

Нужен `client_id` приложения SoundCloud (создаётся на [developers.soundcloud.com](https://developers.soundcloud.com/)). Если API блокирует запросы из браузера (CORS), укажите прокси — на сайте это воркер из `server/cloudflare-worker`, в exe прокси уже встроен.

## CORS-прокси для веб-версии

Воркер [`server/cloudflare-worker/worker.js`](server/cloudflare-worker/worker.js) проксирует `GET`-запросы к `api.music.yandex.net`, `api-v2.soundcloud.com` и `api.spotify.com`, пробрасывая `Authorization` и `Accept-Language`.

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

Сценарий `oauth` в `tools/uitest.py` проверяет весь вход через Яндекс ID без реального Яндекса: поднимает локальный `code_challenge` (PKCE S256), перехватывает `oauth.yandex.ru/authorize`, `oauth.yandex.ru/token` и `api.music.yandex.net`, проверяет обмен кода, синхронизацию, обновление токена, отключение и ошибки (`state`, `access_denied`).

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

**English (short):** Novera is a premium Russian-language music player available as a [web app](https://qpepmep.github.io/Novera/) and a portable Windows executable ([Novera.exe](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)). It ships with 8 originally synthesized tracks, 8 animated themes, synchronized lyrics, an equalizer, a visualizer, local file import and integrations with Yandex Music (OAuth PKCE login via Yandex ID), Spotify and SoundCloud. Sources live in [`docs/`](docs/); build with `.\build.ps1` (see [requirements-build.txt](requirements-build.txt)).
