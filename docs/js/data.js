/* Novera static data: themes, providers, curated playlists */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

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

  NP.PROVIDERS_META = {
    demo: {
      id: 'demo', name: 'Novera Local', short: 'Локально', color: '#9ad1c3', bg: '#18211f',
      tag: 'Встроено', icon: 'N', desc: 'Восемь оригинальных треков, синтезированных специально для Novera. Работают всегда и полностью офлайн.',
      features: ['Полное воспроизведение', 'Тексты с синхронизацией', 'Плейлисты и лайки', 'Без интернета'],
      auth: null,
      note: 'Демо-каталог всегда доступен и не требует подключения.',
    },
    spotify: {
      id: 'spotify', name: 'Spotify', short: 'Spotify', color: '#73c08c', bg: '#16231b',
      tag: 'OAuth PKCE', icon: 'S', desc: 'Импортируйте свои плейлисты, ищите треки и слушайте превью. Вход напрямую, без сервера.',
      features: ['Поиск по каталогу', 'Импорт плейлистов и лайков', 'Обложки и метаданные', '30-сек превью, если доступны'],
      auth: [
        { key: 'clientId', label: 'Client ID', type: 'text', placeholder: 'Например, 5f1a…', hint: 'Создайте приложение в Spotify Developer Dashboard.' },
        { key: 'token', label: 'Access token (вручную)', type: 'password', placeholder: 'Необязательно', hint: 'Можно вставить готовый токен, если OAuth недоступен.' },
      ],
      oauth: 'spotify',
      note: 'Для полного воспроизведения нужен Spotify Premium и Web Playback SDK. Novera импортирует библиотеку и играет превью.',
      steps: [
        'Откройте developer.spotify.com/dashboard и создайте приложение.',
        'Добавьте Redirect URI, который показан ниже, в настройках приложения.',
        'Вставьте Client ID, нажмите «Войти через Spotify» и разрешите доступ.',
        'Если вход недоступен, вставьте access token вручную.',
      ],
      link: 'https://developer.spotify.com/dashboard',
    },
    yandex: {
      id: 'yandex', name: 'Яндекс Музыка', short: 'Яндекс', color: '#dcc35a', bg: '#242014',
      tag: 'Вход по коду · Яндекс ID', icon: 'Я', desc: 'Поиск, библиотека и плейлисты Яндекс Музыки. Вход через Яндекс ID по коду устройства — без Client ID и ручного токена.',
      features: ['Вход через Яндекс ID по коду', 'Поиск треков', 'Импорт плейлистов', 'Воспроизведение в Novera'],
      auth: null,
      oauth: 'yandex-device',
      note: 'API Яндекс Музыки неофициальный и не отдаёт CORS-заголовки: в приложении Novera запросы идут через встроенный локальный прокси, а на сайте понадобится свой CORS-прокси (Cloudflare Worker из папки server/). Если Яндекс отвечает HTTP 451, отключите VPN или выберите российский сервер. Треки играют прямо в Novera; без подписки Яндекс Плюс часть треков может быть доступна только как предпросмотр.',
      steps: [
        'Нажмите «Войти через Яндекс» — появится код и ссылка на ya.ru/device.',
        'Откройте ya.ru/device, введите код и подтвердите вход под своим Яндекс ID.',
        'Novera сама получит токен, синхронизирует плейлисты и треки.',
        'На сайте (github.io) укажите CORS-прокси — например, Cloudflare Worker из папки server/. В приложении Novera прокси уже встроен.',
      ],
      link: 'https://ya.ru/device',
    },
    soundcloud: {
      id: 'soundcloud', name: 'SoundCloud', short: 'SoundCloud', color: '#dd9670', bg: '#241a15',
      tag: 'Client ID', icon: 'SC', desc: 'Поиск и стриминг независимой музыки. Подключение по client_id приложения SoundCloud.',
      features: ['Поиск треков', 'Стриминг, если доступен', 'Обложки и волны', 'Ссылки на оригинал'],
      auth: [
        { key: 'clientId', label: 'client_id', type: 'password', placeholder: 'Ваш client_id', hint: 'Берётся из запросов api-v2.soundcloud.com или из зарегистрированного приложения.' },
        { key: 'proxy', label: 'CORS-прокси (необязательно)', type: 'text', placeholder: 'https://your-proxy/?url=', hint: 'Если API блокирует браузерные запросы.' },
      ],
      note: 'Некоторые треки SoundCloud запрещают стриминг вне сервиса. Такие треки открываются по ссылке.',
      steps: [
        'Зарегистрируйте приложение на developers.soundcloud.com или возьмите client_id из DevTools.',
        'Вставьте client_id и нажмите «Подключить».',
        'При ошибках CORS укажите прокси.',
      ],
      link: 'https://developers.soundcloud.com',
    },
    vk: {
      id: 'vk', name: 'VK Музыка', short: 'VK', color: '#7aa7f0', bg: '#1b2740',
      tag: 'Токен доступа', icon: 'VK', desc: 'Поиск, плейлисты и любимые треки VK Музыки. Подключение по токену доступа — пароль от аккаунта вводить не нужно.',
      features: ['Поиск по каталогу VK', 'Моя музыка и плейлисты', 'Обложки и метаданные', 'Воспроизведение в Novera'],
      auth: [
        { key: 'token', label: 'Токен доступа VK', type: 'password', placeholder: 'vk1.a… или ссылка с access_token=…', hint: 'Токен с доступом к VK Музыке (начинается с vk1.… у новых токенов). Можно вставить и ссылку вида https://…/blank.html#access_token=… — Novera сама достанет токен. Хранится только на этом устройстве.' },
        { key: 'proxy', label: 'CORS-прокси (необязательно)', type: 'text', placeholder: 'https://your-proxy/?url=', hint: 'Нужен только на сайте (github.io): VK API не отдаёт CORS-заголовки. В приложении Novera запросы уже идут через встроенный локальный прокси — поле можно не заполнять.' },
      ],
      note: 'VK не выдаёт сторонним приложениям официальный вход в Музыку, поэтому Novera подключается по вашему токену доступа: пароль вводится только на сайте VK. Ссылки на потоки VK действуют ограниченное время — Novera обновляет их автоматически. Часть треков может быть недоступна для прослушивания вне приложения VK.',
      steps: [
        'Получите токен доступа VK Музыки (vk1.…) — например, через открытый проект vk-audio-token или инструкции для VK Web в его README.',
        'Вставьте токен (или ссылку с access_token) в поле выше и нажмите «Подключить».',
        'Novera проверит вход, импортирует вашу музыку и плейлисты из VK.',
        'На сайте (github.io) укажите CORS-прокси — Cloudflare Worker из папки server/. В Novera.exe прокси уже встроен.',
      ],
      link: 'https://github.com/ilyhalight/vk-audio',
    },
  };

  NP.CURATED_PLAYLISTS = [
    {
      id: 'for-you', title: 'Для вас', description: 'Восемь треков, с которых начинается Novera', tag: 'Микс',
      colors: ['#3ef0c2', '#8b5cf6'], trackIds: ['aurora-drift', 'neon-highway', 'glass-garden', 'midnight-rain', 'deep-space', 'sakura-breeze', 'golden-hour', 'static-bloom'],
    },
    {
      id: 'night-drive', title: 'Ночной драйв', description: 'Неон, скорость и пустые шоссе', tag: 'Ночью',
      colors: ['#ff2e97', '#00e5ff'], trackIds: ['neon-highway', 'deep-space', 'static-bloom', 'aurora-drift'],
    },
    {
      id: 'deep-focus', title: 'Глубокий фокус', description: 'Ничего лишнего — только вы и работа', tag: 'Фокус',
      colors: ['#3ef0c2', '#38bdf8'], trackIds: ['aurora-drift', 'glass-garden', 'midnight-rain', 'sakura-breeze'],
    },
    {
      id: 'warm-evening', title: 'Тёплый вечер', description: 'Плед, чай и мягкий свет', tag: 'Вечер',
      colors: ['#f59e0b', '#fb7185'], trackIds: ['golden-hour', 'sakura-breeze', 'midnight-rain', 'glass-garden'],
    },
    {
      id: 'cosmic', title: 'Космос внутри', description: 'Долгие волны для больших мыслей', tag: 'Атмосфера',
      colors: ['#c084fc', '#38bdf8'], trackIds: ['deep-space', 'aurora-drift', 'static-bloom', 'neon-highway'],
    },
    {
      id: 'morning-light', title: 'Утренний свет', description: 'Мягкий старт без спешки', tag: 'Утро',
      colors: ['#ffd1dc', '#fcd34d'], trackIds: ['sakura-breeze', 'glass-garden', 'golden-hour'],
    },
    {
      id: 'rainy-day', title: 'Дождливый день', description: 'Шум дождя и лоу-фай', tag: 'Дождь',
      colors: ['#38bdf8', '#f59e0b'], trackIds: ['midnight-rain', 'glass-garden', 'aurora-drift', 'golden-hour'],
    },
  ];

  NP.GENRES = ['Все', 'Ambient', 'Synthwave', 'Lo-Fi', 'Chillhop', 'Deep House', 'Indie', 'Dream Pop', 'IDM'];
})();
