<div align="center">

<img src="docs/assets/logo.svg" alt="Novera" width="72" height="72">

# Novera

**Спокойный музыкальный плеер для Windows и браузера.**  
Яндекс Музыка, VK Музыка, Spotify, SoundCloud и локальные файлы — в одном тихом интерфейсе.

[![Сайт Novera](https://img.shields.io/badge/сайт-Novera-9ad1c3?style=flat-square&labelColor=0b0c0e)](https://qpepmep.github.io/Novera/site/)
[![Веб-версия](https://img.shields.io/badge/веб--версия-открыть-9ad1c3?style=flat-square&labelColor=0b0c0e)](https://qpepmep.github.io/Novera/)
[![Скачать Novera.exe](https://img.shields.io/badge/скачать-Novera.exe-9ad1c3?style=flat-square&labelColor=0b0c0e&logo=windows&logoColor=9ad1c3)](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)

[Сайт](https://qpepmep.github.io/Novera/site/) · [Веб-версия](https://qpepmep.github.io/Novera/) · [Скачать для Windows](https://github.com/qpepmep/Novera/releases/latest) · [VK Музыка](#vk-музыка) · [Яндекс Музыка](#яндекс-музыка-вход-по-коду-и-воспроизведение) · [CORS-прокси](#cors-прокси-для-веб-версии)

</div>

![Главная страница Novera в теме Aurora](screenshots/home-1440.jpg)

## Что такое Novera

Novera — лёгкий музыкальный плеер с одним акцентным цветом, плоскими поверхностями и тонкими линиями. В нём нет рекламы, бесконечных лент и визуального шума: только ваша музыка, аккуратные списки и спокойные визуализаторы.

- **Только ваша музыка** — встроенных демо-треков нет. Пока не подключён хотя бы один сервис, показывается спокойный экран подключения; уже выполненный вход (например, в `Novera.exe`) подхватывается сразу.
- **8 тем оформления** — Aurora, Nebula, Neon, Vinyl, Sakura, Cyber, Sunset и светлая Minimal. Темы меняют палитру и характер фона, а в Студии тем можно собрать собственное оформление.
- **4 спокойных визуализатора** — «Столбцы», «Горизонт», «Точки» и «Зеркало». Двигаются в такт треку, на паузе затихают.
- **Полноценный плеер** — очередь, перемешивание, повтор, громкость, кроссфейд, таймер сна, скорость, эквалайзер с восемью пресетами, избранное, недавно прослушанное.
- **Синхронизированные тексты**, полноэкранный режим «Сейчас играет», боковая панель с очередью, текстом и звуком, адаптивная вёрстка для узких окон.
- **Библиотека** — свои плейлисты, лайки, локальные MP3/WAV/FLAC/OGG/M4A-файлы (хранятся в IndexedDB на устройстве), история.
- **Поиск и командная палитра** (`Ctrl+K`), горячие клавиши, контекстные меню, уведомления.
- **Интеграции**: Яндекс Музыка (вход через Яндекс ID по коду и воспроизведение), VK Музыка (по токену доступа), Spotify (OAuth PKCE) и SoundCloud. На странице «Сервисы и интеграции» — четыре компактные карточки с кнопкой «Как подключить».
- **Окно без рамки и «Что нового»** — `Novera.exe` открывается без стандартной рамки, с аккуратной шапкой и кнопками окна. В веб-версии в шапке есть кнопка «Скачать приложение» с номером версии, а страница «Что нового» простыми словами рассказывает, что изменилось в каждом выпуске.

| Сейчас играет | Сервисы и интеграции |
| --- | --- |
| ![Сейчас играет](screenshots/nowplaying.jpg) | ![Сервисы](screenshots/integrations.jpg) |

| Экран подключения | Светлая тема Minimal |
| --- | --- |
| ![Экран подключения](screenshots/gate-1440.jpg) | ![Тема Minimal](screenshots/theme-minimal.jpg) |

| Тема Neon | Тема Sakura |
| --- | --- |
| ![Тема Neon](screenshots/theme-neon.jpg) | ![Тема Sakura](screenshots/theme-sakura.jpg) |

![Студия тем](screenshots/modal-theme-studio.jpg)

## Скачать и запустить

### Windows: `Novera.exe`

1. Скачайте [**Novera.exe**](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe) (~30 МБ).
2. Запустите файл. Это портативное приложение: установка не нужна, рядом с exe ничего не создаётся.
3. При первом запуске Windows SmartScreen может предупредить, что издатель не указан (файл не подписан сертификатом) — нажмите **«Подробнее» → «Выполнить в любом случае»**.

Как это работает: `Novera.exe` — это Python-оболочка (`launcher.py`), упакованная PyInstaller. Она поднимает локальный сервер на `http://127.0.0.1:47317/` (с поддержкой HTTP Range для перемотки аудио и встроенным CORS-прокси) и открывает интерфейс в нативном окне без стандартной рамки через WebView2 (Microsoft Edge WebView2 Runtime уже есть в Windows 10/11); окно перетаскивается за шапку, кнопки свернуть/развернуть/закрыть — в правом верхнем углу. Повторный запуск той же версии не открывает второе окно, а показывает уже работающее; если в памяти осталась старая версия, новая сборка откроется на следующем свободном порту со своим окном.

### Веб-версия и сайт

- **[Сайт Novera](https://qpepmep.github.io/Novera/site/)** — что это за плеер, возможности, скриншоты, ответы на вопросы и кнопка скачивания.
- **[Веб-версия](https://qpepmep.github.io/Novera/)** — та же Novera прямо в браузере. Раздаётся GitHub Pages из папки [`docs/`](docs/) ветки `main` и обновляется автоматически после каждого пуша. Лендинг лежит в [`docs/site/`](docs/site/).

## Интеграции

Плеер открывается только после подключения хотя бы одного сервиса: пока сервисов нет, показывается экран подключения, а встроенных демо-треков в Novera нет. Уже выполненный вход (например, в `Novera.exe`) подхватывается сразу. У каждой карточки сервиса есть кнопка «Как подключить» с пошаговой инструкцией.

Все токены и ключи хранятся только в локальном хранилище браузера/WebView2 на вашем устройстве и отправляются только в API самих сервисов.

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
- ссылка живёт в памяти трека 10 минут и затем получается заново; `<audio>` играет поток напрямую с CDN Яндекса, а следующий трек очереди разрешается заранее — переключение происходит без паузы;
- если Яндекс отдаёт только предпросмотр (`preview: true`), трек всё равно играет, а Novera предупреждает, что полная версия доступна с подпиской Яндекс Плюс; если поток не получен — показывается причина (VPN/451, истёкший токен, нет подписки) и кнопка «Открыть» в Яндекс Музыке.

> **CORS.** `api.music.yandex.net` не отдаёт CORS-заголовки, поэтому браузер не может обращаться к нему напрямую с чужого домена. В `Novera.exe` запросы к API и к `downloadInfoUrl` идут через встроенный локальный прокси (`http://127.0.0.1:47317/__novera/proxy?url=…`, разрешены `api.music.yandex.net`, `api-v2.soundcloud.com`, `api.spotify.com`, `api.vk.ru`, `api.vk.com` и `*.yandex.net`) — там вход, синхронизация и воспроизведение работают сразу. В веб-версии на GitHub Pages укажите свой CORS-прокси в карточке интеграции — готовый воркер лежит в [`server/cloudflare-worker`](server/cloudflare-worker). Без прокси сайт покажет ошибку CORS.

> **VPN и HTTP 451.** Если включён VPN с зарубежным сервером (например, Германия или ЕС), API Яндекс Музыки отвечает `451 Unavailable For Legal Reasons` — поиск, синхронизация и воспроизведение не работают. Отключите VPN для Novera или выберите российский сервер: Novera покажет понятное сообщение вместо пустого списка.

> API Яндекс Музыки неофициальный. Novera импортирует метаданные, плейлисты и поиск и воспроизводит треки по прямым ссылкам, которые отдаёт сам Яндекс; без подписки Яндекс Плюс часть треков может быть доступна только как 30-секундный предпросмотр. Кнопка «Открыть в сервисе» остаётся запасным вариантом.

### VK Музыка

Novera подключается к VK Музыке по **токену доступа** — пароль от аккаунта VK она не запрашивает.

1. Откройте **Сервисы и интеграции → VK Музыка**.
2. Вставьте токен доступа в поле «Токен доступа» (принимается и целая ссылка с `access_token=…`, и строка с префиксом `Bearer`).
3. При необходимости укажите **CORS-прокси** — он нужен только в веб-версии на GitHub Pages. В `Novera.exe` прокси уже встроен, поле можно оставить пустым.
4. Нажмите «Подключить и синхронизировать».

Что поддерживается:

- **Каталог, поиск, плейлисты и любимые треки** для современных токенов `vk1.…` — через `https://api.vk.ru/method/catalog.*` (`v=5.282`, `client_id=6287487`), а также `execute.getPlaylist` для треков плейлистов;
- **старые токены** (не `vk1.…`) — через `audio.get`, `audio.getPlaylists` и `audio.getById` по `api.vk.ru/method/` (`v=5.131`);
- треки воспроизводятся по прямым ссылкам `Audio.url` (MP3/HLS), которые возвращает сам VK; ссылки живут ограниченное время и автоматически обновляются через `audio.getById`;
- если VK не отдал поток или запретил доступ к аудио, Novera объясняет причину и предлагает кнопку **«Открыть»** — трек откроется в VK (`vk.com/audio?z=audio_<owner>_<id>`);
- ошибки сопоставляются с понятными сообщениями: истёкший токен (код 5), доступ запрещён (15), слишком много запросов (6), капча (14), недоступность API или CORS-прокси.

> API VK Music неофициальный и не имеет публичной документации для сторонних плееров; набор методов и требования могут измениться со стороны VK. Novera не хранит медиатеку и использует только те потоки, которые отдаёт сервис. Токен хранится локально и отправляется только в `api.vk.ru`.

### Spotify

1. Создайте приложение в [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Добавьте Redirect URI: `http://127.0.0.1:47317/` (exe) и/или `https://qpepmep.github.io/Novera/` (сайт).
3. Вставьте Client ID в карточку Spotify и нажмите «Войти и подключить». Используется OAuth PKCE; при необходимости можно вставить access token вручную.

### SoundCloud

Нужен `client_id` приложения SoundCloud (создаётся на [developers.soundcloud.com](https://developers.soundcloud.com/)). Если API блокирует запросы из браузера (CORS), укажите прокси — на сайте это воркер из `server/cloudflare-worker`, в exe прокси уже встроен.

## CORS-прокси для веб-версии

Воркер [`server/cloudflare-worker/worker.js`](server/cloudflare-worker/worker.js) проксирует `GET`-запросы к `api.music.yandex.net`, `api.vk.ru`, `api.vk.com`, `api-v2.soundcloud.com`, `api.spotify.com` и `*.yandex.net` (XML/JSON `downloadInfoUrl` для потоков Яндекс Музыки), пробрасывая `Authorization` (только API-хостам) и `Accept-Language`.

Деплой без CLI: [dash.cloudflare.com](https://dash.cloudflare.com) → **Workers & Pages** → **Create Worker** → вставить `worker.js` → **Deploy**. Полученный адрес `https://novera-proxy.<поддомен>.workers.dev` вставьте в поле **«CORS-прокси»** в карточке нужного сервиса на сайте. Подробнее — в [server/cloudflare-worker/README.md](server/cloudflare-worker/README.md).

## Структура репозитория

```
docs/                      веб-приложение и сайт (GitHub Pages раздаёт папку docs/ из ветки main)
  index.html               веб-версия плеера
  css/                     style.css, views.css, overlays.css, modals.css, minimal.css
  js/                      core, data, catalog, lyrics, audio, player, visualizer,
                           background, providers, ui, views, ui-modals, app
  assets/                  логотип и иконка (изображения и аудио треков не хранятся)
  site/                    сайт-лендинг: index.html, site.css, site.js, assets/
launcher.py                настольная оболочка: локальный сервер + Range + CORS-прокси + WebView2 без рамки
Novera.spec                конфигурация PyInstaller (onefile, без консоли)
icon.ico                   иконка приложения
build.ps1                  сборка dist\Novera.exe
server/cloudflare-worker/  CORS-прокси для веб-версии (Cloudflare Worker)
tools/                     dev-сервер и UI-тесты (Playwright) + вспомогательные скрипты
screenshots/               скриншоты для README
```

Приложение написано на «чистом» JavaScript (классические скрипты без сборщика), CSS и Canvas/Web Audio API. Внешних шрифтов и CDN нет.

## Разработка

```powershell
# 1) Только веб-версия и сайт (статика из docs/, без встроенного прокси)
python tools/serve.py                  # http://127.0.0.1:4173/ и /site/

# 2) Полноценный локальный запуск: сервер 127.0.0.1:47317 + прокси + окно WebView2
python -m pip install -r requirements-build.txt
python launcher.py                     # нативное окно без рамки
python launcher.py --browser           # сервер + системный браузер
python launcher.py --debug             # с DevTools
python launcher.py --no-window         # только сервер (для отладки)

# 3) Сборка exe
.\build.ps1                            # dist\Novera.exe (~30 МБ)

# 4) UI-тесты (нужны Google Chrome и playwright: pip install playwright pillow)
#    подмена API работает на dev-сервере без встроенного прокси:
python -X utf8 tools/serve.py docs 4173
$env:NOVERA_URL = 'http://127.0.0.1:4173/'
python -X utf8 tools/uitest.py         # сценарии gate, vk, misc
```

Сценарий `gate` проверяет, что без подключённых сервисов показан экран подключения, плеер и горячие клавиши заблокированы, демо-треков и старых плейлистов нет, а страницы «Что нового» и «Сервисы и интеграции» устроены как задумано (4 компактные карточки, кнопка «Как подключить», ссылка на скачивание с версией).

Сценарий `vk` проверяет VK Музыку с перехватом `api.vk.ru/method/**`: подключение по токену из ссылки прямо с экрана подключения, импорт треков и плейлистов, воспроизведение и обновление ссылки через `audio.getById`, поиск по VK, а также отключение — после него плеер снова закрывается экраном подключения.

Сценарий `misc` проверяет командную палитру без демо-команд, все 8 тем (светлая Minimal остаётся светлой) и модальные окна. Сценарий `misc` также можно запускать отдельно: `python -X utf8 tools/uitest.py misc`.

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
gh release upload v1.1.0 dist\Novera.exe --clobber
```

### Что нового в 1.1.0

- Плеер закрыт, пока не подключён хотя бы один сервис: вместо демо-каталога показывается экран подключения с четырьмя сервисами. Уже выполненный вход в Яндекс Музыку в приложении проходит сразу.
- Встроенные демо-треки, подборки и обложки удалены — Novera играет только вашу музыку.
- Страница «Сервисы и интеграции» стала компактной: четыре карточки и кнопка «Как подключить» с пошаговой инструкцией в окне.
- `Novera.exe` открывается в окне без рамки: своя шапка, перетаскивание за неё, кнопки свернуть/развернуть/закрыть.
- В веб-версии появилась кнопка «Скачать приложение» с версией и страница «Что нового» с историей версий простыми словами.

## Технологии

- Vanilla JS (ES2020), CSS custom properties, Canvas 2D, Web Audio API, IndexedDB.
- Python 3.13, [pywebview](https://pywebview.flowrl.com/) 6.x + Edge WebView2, PyInstaller 6.x (onefile).
- GitHub Pages (папка `docs/`), GitHub Releases (ассеты), Cloudflare Workers (опциональный CORS-прокси для сайта).
- Тесты: Playwright (Chromium/Chrome) + CDP-скриншоты.

## Лицензия и правовая информация

Код и контент репозитория распространяются по лицензии [MIT](LICENSE). Яндекс Музыка, VK Музыка, Spotify и SoundCloud — товарные знаки соответствующих правообладателей; Novera не аффилирована с ними, использует публичные (для Яндекса, VK и SoundCloud — неофициальные) API и не хранит медиатеку сервисов.

---

**English (short):** Novera is a calm, minimalist Russian-language music player available as a [web app](https://qpepmep.github.io/Novera/), a [landing site](https://qpepmep.github.io/Novera/site/) and a portable Windows executable ([Novera.exe](https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe)). There is no built-in demo music: the player stays on a setup screen until at least one service (Yandex Music via device-code login, VK Music via access token, Spotify via OAuth PKCE, SoundCloud) is connected. Version 1.1.0 adds a compact services page with «Как подключить» guides, a frameless window in the exe, a «Скачать приложение» button with the version in the web app and a «Что нового» changelog page. Other features: 8 themes, 4 calm visualizers, an equalizer, local file import. Sources live in [`docs/`](docs/); build with `.\build.ps1` (see [requirements-build.txt](requirements-build.txt)).
