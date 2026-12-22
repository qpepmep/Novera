/* Novera static data: themes, providers, versions */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  /* Версия приложения (показывается в интерфейсе и в кнопке «Скачать приложение»). */
  NP.APP_VERSION = '1.1.0';
  NP.APP_VERSION_NAME = '1.1';
  NP.DOWNLOAD_URL = 'https://github.com/qpepmep/Novera/releases/latest/download/Novera.exe';
  NP.RELEASES_URL = 'https://github.com/qpepmep/Novera/releases';

  /* История версий — простыми словами, без технических подробностей. */
  NP.CHANGELOG = [
    {
      version: '1.1.0', date: '22 декабря 2026', title: 'Плеер без лишнего', current: true,
      summary: 'Вход в плеер теперь только после подключения сервиса, а оформление стало компактнее.',
      changes: [
        { icon: 'plug', text: 'Чтобы начать слушать, подключите хотя бы один сервис — Яндекс Музыку, VK Музыку, Spotify или SoundCloud. Пока сервис не подключён, плеер закрыт.' },
        { icon: 'trash', text: 'Убрали встроенные демо-треки и подборки: в Novera звучит только ваша музыка.' },
        { icon: 'grid', text: 'Страница «Сервисы» стала компактнее: короткие карточки и кнопка «Как подключить» у каждого сервиса.' },
        { icon: 'maximize', text: 'Приложение для Windows теперь без рамки — с собственной панелью окна и плавным перетаскиванием.' },
        { icon: 'download', text: 'В верхней панели веб-версии появилась кнопка «Скачать приложение» с номером версии.' },
        { icon: 'sparkles', text: 'Добавили раздел «Что нового» — коротко о том, что изменилось в каждой версии.' },
      ],
    },
    {
      version: '1.0.0', date: '21 декабря 2026', title: 'Первый выпуск', current: false,
      summary: 'Novera выходит на GitHub Pages и в виде приложения Novera.exe.',
      changes: [
        { icon: 'palette', text: 'Спокойное оформление: восемь тем, включая светлую, и мягкие визуализаторы.' },
        { icon: 'music', text: 'Плеер с очередью, текстами, эквалайзером, кроссфейдом и таймером сна.' },
        { icon: 'plug', text: 'Подключение Яндекс Музыки, Spotify и SoundCloud.' },
        { icon: 'headphones', text: 'Приложение для Windows и сайт с описанием возможностей.' },
      ],
    },
  ];

  NP.THEMES = [
    { id: 'aurora', name: 'Aurora', ru: 'Северное сияние', desc: 'Мягкий нефритовый акцент', colors: ['#9ad1c3', '#8fb8de', '#b7a8e0'], mode: 'dark' },
    { id: 'nebula', name: 'Nebula', ru: 'Туманность', desc: 'Сдержанная лаванда', colors: ['#b3a1e6', '#d2a0c4', '#8ea8dc'], mode: 'dark' },
    { id: 'neon', name: 'Neon', ru: 'Ретровейв', desc: 'Приглушённые розовый и циан', colors: ['#e88bb5', '#86c7d6', '#d4bf7c'], mode: 'dark' },
    { id: 'vinyl', name: 'Vinyl', ru: 'Тёплый винил', desc: 'Тёплый янтарь и терракота', colors: ['#d6a26a', '#d18a80', '#dcc089'], mode: 'dark' },
    { id: 'sakura', name: 'Sakura', ru: 'Сакура', desc: 'Пыльная роза', colors: ['#dda0b3', '#e0c3ca', '#b5a1d4'], mode: 'dark' },
    { id: 'cyber', name: 'Cyber', ru: 'Киберпанк', desc: 'Холодный шалфей и сталь', colors: ['#86cfb4', '#89bfd4', '#d0cc8a'], mode: 'dark' },
    { id: 'sunset', name: 'Sunset', ru: 'Закат', desc: 'Тёплый закат без лишнего', colors: ['#dc977a', '#cc8191', '#d9b67f'], mode: 'dark' },
    { id: 'minimal', name: 'Minimal', ru: 'Минимализм', desc: 'Светлая тема и чистая геометрия', colors: ['#4d5cc7', '#2f8fbf', '#b05f95'], mode: 'light' },
  ];

  /* Сервисы, которые можно подключить. Тексты короткие — подробности в окне «Как подключить». */
  NP.PROVIDERS_META = {
    yandex: {
      id: 'yandex', name: 'Яндекс Музыка', short: 'Яндекс', color: '#dcc35a', bg: '#242014',
      tag: 'Вход через Яндекс ID', icon: 'Я',
      desc: 'Поиск, любимые треки и плейлисты. Вход по коду — без пароля и Client ID.',
      features: ['Вход по коду', 'Поиск треков', 'Плейлисты и лайки', 'Воспроизведение в Novera'],
      auth: null,
      oauth: 'yandex-device',
      note: 'На сайте запросам Яндекса нужен CORS-прокси (Cloudflare Worker из папки server/). В приложении Novera прокси уже встроен. Без подписки Яндекс Плюс часть треков доступна только как предпросмотр.',
      steps: [
        'Нажмите «Войти через Яндекс» — появится код и ссылка на ya.ru/device.',
        'Откройте ya.ru/device, введите код и подтвердите вход под своим Яндекс ID.',
        'Novera сама получит доступ, импортирует плейлисты и любимые треки.',
        'На сайте (github.io) укажите CORS-прокси в «Ручной токен и прокси» — в приложении Novera он уже встроен.',
      ],
      link: 'https://ya.ru/device',
      linkLabel: 'ya.ru/device',
    },
    vk: {
      id: 'vk', name: 'VK Музыка', short: 'VK', color: '#7aa7f0', bg: '#1b2740',
      tag: 'Токен доступа', icon: 'VK',
      desc: 'Поиск, плейлисты и любимые треки VK. Подключение по токену доступа.',
      features: ['Поиск по каталогу VK', 'Моя музыка и плейлисты', 'Обложки и метаданные', 'Воспроизведение в Novera'],
      auth: [
        { key: 'token', label: 'Токен доступа VK', type: 'password', placeholder: 'vk1.a… или ссылка с access_token=…', hint: 'Можно вставить ссылку вида https://…/blank.html#access_token=… — Novera сама достанет токен.' },
        { key: 'proxy', label: 'CORS-прокси (необязательно)', type: 'text', placeholder: 'https://your-proxy/?url=', hint: 'Нужен только на сайте. В Novera.exe прокси уже встроен.' },
      ],
      note: 'VK не даёт сторонним приложениям официальный вход в Музыку, поэтому Novera подключается по вашему токену: пароль вводится только на сайте VK. Часть треков может быть недоступна вне приложения VK.',
      steps: [
        'Получите токен доступа VK Музыки (начинается с vk1.…) — например, через открытый проект vk-audio-token (ссылка ниже).',
        'Вставьте токен или ссылку с access_token в поле и нажмите «Подключить».',
        'Novera проверит вход и импортирует вашу музыку и плейлисты.',
        'На сайте (github.io) укажите CORS-прокси — Cloudflare Worker из папки server/. В Novera.exe прокси уже встроен.',
      ],
      link: 'https://github.com/ilyhalight/vk-audio',
      linkLabel: 'vk-audio-token',
    },
    spotify: {
      id: 'spotify', name: 'Spotify', short: 'Spotify', color: '#73c08c', bg: '#16231b',
      tag: 'OAuth PKCE', icon: 'S',
      desc: 'Поиск, импорт плейлистов и лайков, воспроизведение превью.',
      features: ['Поиск по каталогу', 'Импорт плейлистов и лайков', 'Обложки и метаданные', 'Превью по 30 секунд'],
      auth: [
        { key: 'clientId', label: 'Client ID', type: 'text', placeholder: 'Например, 5f1a…', hint: 'Создайте приложение в Spotify Developer Dashboard.' },
        { key: 'token', label: 'Access token (вручную)', type: 'password', placeholder: 'Необязательно', hint: 'Если OAuth недоступен.' },
      ],
      oauth: 'spotify',
      note: 'Novera импортирует библиотеку и играет превью. Полное воспроизведение требует Spotify Premium и Web Playback SDK.',
      steps: [
        'Откройте developer.spotify.com/dashboard и создайте приложение.',
        'Добавьте Redirect URI, который показан в карточке Spotify.',
        'Вставьте Client ID, нажмите «Войти через Spotify» и разрешите доступ.',
        'Если вход недоступен, вставьте access token вручную.',
      ],
      link: 'https://developer.spotify.com/dashboard',
      linkLabel: 'Сайт разработчика',
    },
    soundcloud: {
      id: 'soundcloud', name: 'SoundCloud', short: 'SoundCloud', color: '#dd9670', bg: '#241a15',
      tag: 'Client ID', icon: 'SC',
      desc: 'Поиск и стриминг независимой музыки по client_id приложения.',
      features: ['Поиск треков', 'Стриминг, если доступен', 'Обложки и волны', 'Ссылки на оригинал'],
      auth: [
        { key: 'clientId', label: 'client_id', type: 'password', placeholder: 'Ваш client_id', hint: 'Берётся из запросов api-v2.soundcloud.com или из приложения.' },
        { key: 'proxy', label: 'CORS-прокси (необязательно)', type: 'text', placeholder: 'https://your-proxy/?url=', hint: 'Если API блокирует браузерные запросы.' },
      ],
      note: 'Некоторые треки SoundCloud запрещают стриминг вне сервиса — такие треки открываются по ссылке.',
      steps: [
        'Зарегистрируйте приложение на developers.soundcloud.com или возьмите client_id из DevTools.',
        'Вставьте client_id и нажмите «Подключить».',
        'При ошибках CORS укажите прокси.',
      ],
      link: 'https://developers.soundcloud.com',
      linkLabel: 'Сайт разработчика',
    },
  };
})();
