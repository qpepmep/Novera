# Tishora Changelog

Every Tishora release, from the first one to the current one. The current version is **0.2.0**: a native Windows app written in Rust (egui/eframe) and a native Android app written in Kotlin (Jetpack Compose, Media3). Earlier releases were renumbered to `0.1.x` and `0.0.x` with a `-бета` ("beta") suffix; the previous number is shown in parentheses in each heading. Those suffixes are part of the canonical release tags and are kept as-is here. The auto-updater ignores the legacy GitHub tags `v1.x` and `v2.0.0`.

[← README (English)](README.en.md) · [Русская версия](CHANGELOG.md)

## 0.2.0 — One version for Windows and Android

**December 25, 2026.** Tishora comes to Android, and the Windows app gets the same 0.2.0 number: both apps move forward together, with service catalogues, My Wave and local files available on both platforms.

- **Android app:** a native player built with Kotlin, Jetpack Compose and Media3 — Yandex Music, VK Music, Spotify and local files in one app.
- **Shared features:** My Wave, search across services and the local library, library, liked tracks, history and custom playlists on your phone and on your computer.
- **On Android:** audio import through the system file picker, a playback notification with controls, sleep timer and appearance settings.
- **Windows 0.2.0:** every feature from 0.1.8 (including VK Mix, Discord Rich Presence and Liquid Glass) is preserved, and the version now matches Android.
- **Updating:** the Windows auto-updater offers 0.2.0 in one click; Settings now has a button that opens the Tishora website.

## 0.1.8 — VK Mix: a real stream with its own settings

**December 25, 2026.** VK Mix now loads a stream of VK recommendations and keeps it going as you listen; Yandex My Wave and VK Mix have independent settings.

- **VK Mix stream:** the initial selection and the next batches of tracks load automatically as the queue nears its end.
- **Settings from VK:** VK Mix mood, recognition and language options come from the service; your choices are saved and applied when the mix starts.
- **Own genre:** VK Mix filters the stream by the selected genre and does not mix in playlists.
- **Independent settings:** Yandex My Wave keeps its own genre, diversity and language, while VK Mix has VK settings and a separate genre filter. Switching services only shows that wave's settings.

## 0.1.7 — The Tishora icon is back

**December 24, 2026.** Fixed the app logo and added the new silver Tishora icon for the window, File Explorer and Task Manager.

- **Logo restored:** in 0.1.6, `icon.png` was actually an SVG file with a PNG extension, so the logo failed to load in the Tishora interface and window.
- **New Tishora icon:** the silver liquid-glass logo is used across the app, on the taskbar and as the executable's icon.
- **Icon inside `Tishora.exe`:** the icon is embedded in the executable's resources and is shown in File Explorer and Task Manager.
- **Discord Rich Presence** and all other features from 0.1.6 are preserved.

## 0.1.6 — Discord Rich Presence

**December 24, 2026.** The current track, artist, progress and an “Open track” button can now be shown in your Discord status.

- **Discord Rich Presence:** enable it in Tishora's settings; the built-in Tishora Media application is used by default, and the Application ID field can be left empty or set to your own app from the Discord Developer Portal.
- **Live status:** track title, artist and album, playback progress and an “Open track” button for tracks with a link; when paused, the timer is hidden and a “Paused” note is added.
- **Automatic connection:** the status is cleared when playback stops, and Tishora reconnects on its own when Discord starts or restarts.
- **Privacy:** the option is off by default, and existing Tishora settings are preserved after updating.

## 0.1.5 — Liquid Glass and dark theme

**December 24, 2026.** Customisable translucent Liquid Glass, a standalone dark theme and a more responsive My Wave.

- **Liquid Glass:** 10 accent colours plus “Standard”, which follows the current theme's accent.
- **Glass controls:** separate matte and blur-strength sliders; both values are saved in settings.
- **Dark theme:** available with both the regular opaque style and Liquid Glass. Dark glass uses deep panels and a soft blue glow.
- **Cleaner window edges:** removed the bright outline from glass panels and the Windows system border.
- **My Wave:** sped up track selection for large synchronised libraries to keep Home responsive.
- **Service recommendations:** connected Yandex Music and VK request Rotor/VK Audio recommendations; Spotify uses the Recommendations API seeded with your tracks. Tracks not in the local library are added to the wave; a failing source does not block the others.
- **Catalogue search:** results are grouped into tracks, artists, albums and playlists; search is paginated with a bounded page count and cached for five minutes.
- **Playlists:** sync no longer stops at only a few playlists and fetches playlist tracks in pages. Added separate Yandex Music and Spotify “Liked” collections and the VK audio collection.
- **Compact navigation:** playlists are grouped into collapsible service sections, and My Wave has its own quick-access item.
- **Settings compatibility:** new Glass options have safe defaults; existing user settings are not forcibly reset.

## 0.1.4 — Search and My Wave fixes

**December 23, 2026.** Fixed external search, playback of found tracks and My Wave selection.

- VK tracks without a ready-to-play URL stay in search results; a fresh stream URL is requested on playback.
- Tracks found in the external catalogue can be played and queued; stale search responses no longer replace newer results.
- My Wave excludes duplicates and unplayable tracks, chooses its anchor album more reliably and alternates artists and albums.
- VK login uses the current `oauth.vk.ru` OAuth domain.
- Update notifications show the version number and remain available in the window title bar.

## 0.1.3 — Native Rust app

**December 23, 2026.** Tishora has been rewritten in Rust: the same window without WebView, noticeably less CPU and memory load, and your services, themes and favourite tracks are still there. The Home page gained animations and "Моя волна" (My Wave), and themes now change the palette of the whole interface.

- **The Windows app is now native:** Rust and egui instead of WebView2 — the window opens faster and barely loads the system.
- **"Моя волна" (My Wave) on the Home page:** pick a mood — calm, sad, cheerful, upbeat, for sleep, on the road, romantic or focus — and an anchor album, and Tishora will select tracks by genre and your tastes.
- **Animations on the Home page and in the player:** a floating cover with orbits, live Wave lines, smoothly appearing sections, and the Back, Play/Pause and Next buttons respond to hover, press and loading.
- **Yandex Music, VK Music and Spotify logos** in the service cards and on the website — recognizable marks instead of letters.
- **First launch migrates** logins, playlists, likes, history and settings from the previous Tishora version automatically.
- **All 8 themes change not only the accent,** but also the background, panels and borders, smoothly blending into each other when switching.
- **Auto-update** checks GitHub for new releases and installs them in one click.

## 0.1.2-бета — New name and logo: Tishora (formerly 2.0.0)

**December 22, 2026.** The player changed its name to Tishora and got a new logo: a strict white letter "T" with two orbital strokes around it on a dark background. Everything you have saved — services, playlists, settings and local files — moves over automatically.

- **Tishora is the new name of the player:** "тишина" (silence) and "аврора" (aurora) in one word. The new logo is a strict white letter "T" with two orbital strokes around it, like an inclined orbit, on a dark rounded square.
- **Service logins and all saved data migrate from the old name automatically:** on first launch Tishora picks up connected Yandex Music, VK Music and Spotify, playlists, likes, history and settings.
- **The app file is now called `Tishora.exe`,** and the website and updates moved to the new address. Auto-update keeps working as before.
- **When Spotify refuses API access, Tishora explains why in plain words:** a personal app needs an active Spotify Premium subscription on its owner's account, and other accounts must be added in User Management (up to 5 users).
- **After getting Premium or adding an account,** just press "Синхронизировать" (Sync) — there is no need to recreate the app or log in again.

## 0.1.1-бета — Spotify in a separate window (formerly 1.3.0)

**December 22, 2026.** Spotify now connects in a separate login window and imports your library deeper, and we removed SoundCloud: the service closed API access to third-party players, so its card stopped working.

- **In `Tishora.exe`, Spotify connects in a separate window:** enter the app's Client ID, press "Войти через Spotify" (Log in with Spotify) and allow access — the window closes itself and Tishora imports your liked tracks and playlists.
- **In the web version, login opens in a separate popup** and does not navigate away from the page; if the browser blocks it, Tishora returns to the page and finishes the login itself.
- **The Spotify token refreshes automatically,** even if it has already expired, and the library is imported deeper: up to 300 liked tracks and up to 200 tracks from each playlist.
- **Tishora plays 30-second Spotify previews,** and for tracks without a preview it explains why and offers to open the track in Spotify.
- **SoundCloud removed:** the service closed API access to third-party players and playback stopped working. We removed the non-working card to save your time and focused on the three services that really connect: Yandex Music, VK Music and Spotify.
- **Old SoundCloud data on the device is cleaned up automatically,** and the service list now has three cards.

## 0.1.0-бета — One-click update (formerly 1.2.0)

**December 22, 2026.** `Tishora.exe` now checks for new releases by itself and shows an "Обновить до …" (Update to …) button — the update is downloaded and installed without visiting the website.

- **When a new version is out,** an "Обновить до …" button appears in the `Tishora.exe` title bar: click it and the app downloads the update, verifies the file and restarts in the new version.
- **Tishora checks for updates by itself** at startup and every few hours. If nothing new is available, no extra buttons or windows appear.
- **The "Что нового" (What's new) page and Settings** show which version is installed and whether an update is available; there you can also check for updates manually and read the list of changes.
- **The web version updates as before** — automatically when you reload the page; the update button exists only in the Windows app.

## 0.0.4-бета — VK login works again (formerly 1.1.2)

**December 22, 2026.** VK updated its login page — the login window now opens the "VK Музыка" (VK Music) app, and signing in with a phone number or email and password works as usual again.

- **The "Войти через VK" (Log in with VK) button in `Tishora.exe`** opens a working login window again: phone or email, password and confirmation code are accepted without the "Unknown method passed" error.
- **In the web version, the "Войти через VK" link** leads to the same working login page — after logging in, copy the link from the address bar and paste it into the field as before.
- **VK Music connects and imports tracks and playlists as before** — the token is now issued by the "VK Музыка" app, so the catalogue and playback remain available.

## 0.0.3-бета — One-click VK login (formerly 1.1.1)

**December 22, 2026.** VK Music can now be connected right from Tishora — no need to hunt for tokens on third-party websites.

- **`Tishora.exe` got a "Войти через VK" (Log in with VK) button:** a separate VK login window opens, and after logging in Tishora connects VK Music and imports your tracks and playlists itself.
- **In the web version there is no need to look for third-party services:** click "Открыть страницу входа VK" (Open the VK login page), log in, copy the link from the address bar and paste it into the field.
- **Manual token entry remains as a fallback** — it is tucked away under "Уже есть токен или ссылка" (Already have a token or link).

## 0.0.2-бета — The player without the clutter (formerly 1.1.0)

**December 22, 2026.** The player now opens only after a service is connected, and the layout became more compact.

- **To start listening, connect at least one service** — Yandex Music, VK Music or Spotify. Until a service is connected, the player stays closed.
- **Built-in demo tracks and collections are gone:** Tishora plays only your music.
- **The "Сервисы" (Services) page became more compact:** short cards and a "Как подключить" (How to connect) button for each service.
- **The Windows app is now frameless** — with its own window bar and smooth dragging.
- **The web version's top bar got a "Скачать приложение" (Download app) button** with the version number.
- **We added a "Что нового" (What's new) section** — a short note on what changed in each version.

## 0.0.1-бета — First release (formerly 1.0.0)

**December 21, 2026.** Tishora launches on GitHub Pages and as the `Tishora.exe` Windows app.

- **Calm design:** eight themes, including a light one, and soft visualizers.
- **A player with a queue, lyrics, an equalizer, crossfade and a sleep timer.**
- **Yandex Music and Spotify connection.**
- **A Windows app and a website describing the features.**
