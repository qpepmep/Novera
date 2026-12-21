/* Novera static data: themes, providers, curated playlists */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  NP.THEMES = [
    { id: 'aurora', name: 'Aurora', ru: 'Северное сияние', desc: 'Ледяное сияние и мягкие волны', colors: ['#3ef0c2', '#38bdf8', '#8b5cf6'], mode: 'dark' },
    { id: 'nebula', name: 'Nebula', ru: 'Туманность', desc: 'Глубокий космос и звёздная пыль', colors: ['#c084fc', '#f472b6', '#60a5fa'], mode: 'dark' },
    { id: 'neon', name: 'Neon', ru: 'Ретровейв', desc: 'Неоновая сетка и закатное солнце', colors: ['#ff2e97', '#00e5ff', '#ffd319'], mode: 'dark' },
    { id: 'vinyl', name: 'Vinyl', ru: 'Тёплый винил', desc: 'Аналоговое тепло и пылинки в луче', colors: ['#f59e0b', '#fb7185', '#fcd34d'], mode: 'dark' },
    { id: 'sakura', name: 'Sakura', ru: 'Сакура', desc: 'Лепестки на ночной воде', colors: ['#ff8fb3', '#ffd1dc', '#c084fc'], mode: 'dark' },
    { id: 'cyber', name: 'Cyber', ru: 'Киберпанк', desc: 'Цифровой дождь и зелёный код', colors: ['#00ff9d', '#00c2ff', '#faff00'], mode: 'dark' },
    { id: 'sunset', name: 'Sunset', ru: 'Закат', desc: 'Тёплые волны и янтарный свет', colors: ['#ff7a45', '#ff3d81', '#ffc24b'], mode: 'dark' },
    { id: 'minimal', name: 'Minimal', ru: 'Минимализм', desc: 'Светлая тишина и чистая геометрия', colors: ['#4f46e5', '#0ea5e9', '#ec4899'], mode: 'light' },
  ];

  NP.PROVIDERS_META = {
    demo: {
      id: 'demo', name: 'Novera Local', short: 'Локально', color: '#3ef0c2', bg: 'linear-gradient(135deg,#0c4a42,#0b2a3a)',
      tag: 'Встроено', icon: 'N', desc: 'Восемь оригинальных треков, синтезированных специально для Novera. Работают всегда и полностью офлайн.',
      features: ['Полное воспроизведение', 'Тексты с синхронизацией', 'Плейлисты и лайки', 'Без интернета'],
      auth: null,
      note: 'Демо-каталог всегда доступен и не требует подключения.',
    },
    spotify: {
      id: 'spotify', name: 'Spotify', short: 'Spotify', color: '#1DB954', bg: 'linear-gradient(135deg,#0b3d22,#071c12)',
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
      id: 'yandex', name: 'Яндекс Музыка', short: 'Яндекс', color: '#FFCC00', bg: 'linear-gradient(135deg,#3a2c04,#1a1402)',
      tag: 'OAuth PKCE · Яндекс ID', icon: 'Я', desc: 'Поиск, библиотека и плейлисты Яндекс Музыки. Вход через Яндекс ID в один клик — без ручного токена.',
      features: ['Вход через Яндекс ID', 'Поиск треков и альбомов', 'Импорт плейлистов', 'Открытие в Яндекс Музыке'],
      auth: [
        { key: 'clientId', label: 'Client ID приложения Яндекс OAuth', type: 'text', placeholder: 'Например, 1a2b3c4d5e6f…', hint: 'Свойства приложения на oauth.yandex.ru. Client Secret не нужен.' },
        { key: 'token', label: 'OAuth-токен (вручную)', type: 'password', placeholder: 'y0_Ag…', hint: 'Запасной вариант, если OAuth недоступен. Хранится только на этом устройстве.' },
        { key: 'proxy', label: 'CORS-прокси (необязательно)', type: 'text', placeholder: 'https://novera-proxy.ваш-ник.workers.dev/', hint: 'Нужен только на сайте: запрос идёт как proxy + полный URL. В приложении Novera запросы к API уже идут через встроенный локальный прокси.' },
      ],
      oauth: 'yandex',
      note: 'API Яндекс Музыки неофициальный и не отдаёт CORS-заголовки. В приложении Novera запросы к нему идут через встроенный локальный прокси, а на сайте понадобится свой CORS-прокси (Cloudflare Worker из папки server/). Треки открываются в Яндекс Музыке.',
      steps: [
        'Откройте oauth.yandex.ru → «Создать приложение» → «Для авторизации пользователей».',
        'Платформа «Веб-сервисы»: добавьте Redirect URI из карточки ниже (для exe и для сайта — оба адреса).',
        'На шаге «Доступ к данным» достаточно базовых прав — специальные права Музыки не нужны.',
        'Скопируйте Client ID из свойств приложения в поле ниже (если он не встроен) и нажмите «Войти через Яндекс».',
        'На сайте (github.io) укажите CORS-прокси — например, Cloudflare Worker из папки server/. В приложении Novera прокси уже встроен.',
      ],
      link: 'https://oauth.yandex.ru',
    },
    soundcloud: {
      id: 'soundcloud', name: 'SoundCloud', short: 'SoundCloud', color: '#FF5500', bg: 'linear-gradient(135deg,#401204,#1c0903)',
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
