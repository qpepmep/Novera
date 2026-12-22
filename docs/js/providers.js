/* Tishora integrations: Spotify (PKCE), Yandex Music, VK Music */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});
  const S = NP.store;
  const utils = NP.utils;

  /* Минимальные права: профиль, свои и совместные плейлисты, любимые треки. */
  const SPOTIFY_SCOPES = 'user-read-private playlist-read-private playlist-read-collaborative user-library-read';
  const SPOTIFY_TOKEN = 'https://accounts.spotify.com/api/token';
  const SPOTIFY_API = 'https://api.spotify.com';
  const SPOTIFY_CALLBACK_PATH = '/__tishora/spotify/callback';
  const YANDEX_TOKEN = 'https://oauth.yandex.ru/token';
  const YANDEX_DEVICE_CODE = 'https://oauth.yandex.ru/device/code';
  const YANDEX_DEVICE_URL = 'https://ya.ru/device';
  /* Публичные client_id/client_secret официального клиента Яндекс Музыки — их используют
     открытые клиенты (MarshalX/yandex-music-token, yamu и др.). Обычное приложение с
     oauth.yandex.ru получает токен только для Яндекс ID, и API Музыки его не принимает.
     Вход идёт по Device Flow: код подтверждается на ya.ru/device, пароль вводится только
     на сайте Яндекса, а Tishora сама забирает токен и синхронизирует библиотеку. */
  const YANDEX_MUSIC_CLIENT_ID = '23cabbbdc6cd418abb4b39c32c41195d';
  const YANDEX_MUSIC_CLIENT_SECRET = '53bc75238f0c4d08a118e51fe9203300';
  /* Соль из подписи прямых ссылок Яндекс Музыки (используется в открытых клиентах). */
  const YANDEX_SIGN_SALT = 'XGRlBW9FXlekgbPrRHuSiA';
  /* client_id официального приложения «VK Музыка»: под ним окно входа VK выдаёт токен,
     и с ним же современный аудио-API (catalog.getAudio, audio.*) принимает этот токен. */
  const VK_MOBILE_CLIENT_ID = '6767438';

  /* MD5 нужен для подписи прямой ссылки на MP3: Web Crypto умеет только SHA. */
  function md5hex(input) {
    const bytes = new TextEncoder().encode(String(input));
    const padded = new Uint8Array((((bytes.length + 8) >> 6) + 1) * 64);
    padded.set(bytes);
    padded[bytes.length] = 0x80;
    const bits = bytes.length * 8;
    const dv = new DataView(padded.buffer);
    dv.setUint32(padded.length - 8, bits >>> 0, true);
    dv.setUint32(padded.length - 4, Math.floor(bits / 4294967296), true);
    let a0 = 0x67452301, b0 = 0xefcdab89, c0 = 0x98badcfe, d0 = 0x10325476;
    const S = [7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
      5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
      4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
      6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21];
    const K = new Uint32Array(64);
    for (let i = 0; i < 64; i++) K[i] = Math.floor(Math.abs(Math.sin(i + 1)) * 4294967296) >>> 0;
    const M = new Uint32Array(16);
    for (let off = 0; off < padded.length; off += 64) {
      for (let i = 0; i < 16; i++) M[i] = dv.getUint32(off + i * 4, true);
      let A = a0, B = b0, C = c0, D = d0;
      for (let i = 0; i < 64; i++) {
        let F, g;
        if (i < 16) { F = (B & C) | (~B & D); g = i; }
        else if (i < 32) { F = (D & B) | (~D & C); g = (5 * i + 1) % 16; }
        else if (i < 48) { F = B ^ C ^ D; g = (3 * i + 5) % 16; }
        else { F = C ^ (B | ~D); g = (7 * i) % 16; }
        F = (F + A + K[i] + M[g]) >>> 0;
        A = D; D = C; C = B;
        B = (B + (((F << S[i]) | (F >>> (32 - S[i]))) >>> 0)) >>> 0;
      }
      a0 = (a0 + A) >>> 0; b0 = (b0 + B) >>> 0; c0 = (c0 + C) >>> 0; d0 = (d0 + D) >>> 0;
    }
    const out = new Uint8Array(16);
    const odv = new DataView(out.buffer);
    odv.setUint32(0, a0, true); odv.setUint32(4, b0, true);
    odv.setUint32(8, c0, true); odv.setUint32(12, d0, true);
    return Array.from(out).map((b) => b.toString(16).padStart(2, '0')).join('');
  }

  function b64url(bytes) {
    let s = '';
    bytes.forEach((b) => { s += String.fromCharCode(b); });
    return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  }
  function randomString(len) {
    const arr = new Uint8Array(len);
    crypto.getRandomValues(arr);
    return b64url(arr);
  }
  async function pkceChallenge(verifier) {
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));
    return b64url(new Uint8Array(digest));
  }
  async function request(url, opts = {}) {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), opts.timeout || 14000);
    try {
      const res = await fetch(url, Object.assign({}, opts, { signal: ctrl.signal }));
      if (!res.ok) {
        let detail = '';
        try { detail = (await res.text()).slice(0, 180); } catch (e) {}
        throw new Error('HTTP ' + res.status + (detail ? ' — ' + detail : ''));
      }
      const ct = res.headers.get('content-type') || '';
      if (ct.includes('json')) return await res.json();
      return await res.text();
    } finally { clearTimeout(timer); }
  }

  const provider = {
    cfg: {},
    state: {},
    redirectUri() {
      if (location.protocol === 'file:') return '';
      /* В Tishora.exe локальный сервер обслуживает отдельный путь-колбэк на loopback-адресе:
         Spotify разрешает для 127.0.0.1 любой порт, поэтому адрес не зависит от занятости порта. */
      if (this.isLauncherOrigin()) return location.origin + SPOTIFY_CALLBACK_PATH;
      const path = location.pathname.replace(/index\.html?$/i, '');
      return location.origin + path;
    },
    isLauncherOrigin() {
      try {
        if (this.localShell) return true;
        if (!/^(127\.0\.0\.1|localhost)$/i.test(location.hostname)) return false;
        const port = Number(location.port || (location.protocol === 'https:' ? '443' : '80'));
        return port >= 47317 && port < 47317 + 40;
      } catch (e) { return false; }
    },
    init() {
      const IDs = ['spotify', 'yandex', 'vk'];
      S.del('provider.demo');
      S.del('provider.demo.imported');
      S.del('provider.demo.synced');
      /* SoundCloud удалён из Tishora: чистим его старые ключи и импортированные данные. */
      S.del('provider.soundcloud');
      S.del('provider.soundcloud.imported');
      S.del('provider.soundcloud.synced');
      IDs.forEach((id) => {
        this.cfg[id] = S.get('provider.' + id, null) || {};
      });
      /* Миграция: раньше вход шёл по PKCE через своё приложение oauth.yandex.ru. Такой токен
         годится только для Яндекс ID — API Яндекс Музыки его не принимает. Сбрасываем его,
         чтобы пользователь вошёл заново по коду устройства (Device Flow). */
      const ycfg = this.cfg.yandex || {};
      if (ycfg.oauth && ycfg.method !== 'device') {
        const keep = {};
        if (ycfg.proxy) keep.proxy = ycfg.proxy;
        this.cfg.yandex = keep;
        if (Object.keys(keep).length) S.set('provider.yandex', keep); else S.del('provider.yandex');
        S.del('provider.yandex.imported');
        S.del('provider.yandex.synced');
        S.del('yandex.pkce');
      }
      IDs.forEach((id) => {
        const cfg = this.cfg[id] || {};
        const imported = S.get('provider.' + id + '.imported', null);
        const connected = !!(cfg.token || cfg.accessToken);
        this.state[id] = { connected, live: false, user: (imported && imported.user) || null, error: null, imported, lastSync: S.get('provider.' + id + '.synced', 0) };
      });
      NP.liveTracks = [];
      IDs.forEach((id) => {
        const st = this.state[id];
        if (st.imported && st.imported.tracks) NP.liveTracks.push(...st.imported.tracks);
      });
      if (this.cfg.spotify && this.cfg.spotify.refreshToken) {
        this.refreshSpotify().then(() => this.sync('spotify')).catch((e) => {
          const cfg = this.cfg.spotify || {};
          if (cfg.expiresAt && Date.now() >= cfg.expiresAt - 60000) {
            this.state.spotify.error = this.spotifyFriendlyError(e);
            NP.bus.emit('providers');
          }
        });
      }
      this.detectShell();
    },
    localProxy(url) { return '__tishora/proxy?url=' + encodeURIComponent(url); },
    /* Настольное приложение (launcher.py) поднимает локальный сервер на 127.0.0.1:47317
       с same-origin прокси для музыкальных API — в exe CORS-прокси настраивать не нужно. */
    detectShell() {
      try {
        if (!/^(127\.0\.0\.1|localhost)$/i.test(location.hostname)) return;
        const port = Number(location.port || (location.protocol === 'https:' ? '443' : '80'));
        /* Порт по умолчанию и следующие 40 портов, которые занимает launcher.py, если 47317 занят. */
        const launcherPort = port >= 47317 && port < 47317 + 40;
        if (!launcherPort && !S.get('shell.local', false)) return;
        fetch('__tishora/ping', { cache: 'no-store' }).then((r) => (r.ok ? r.json() : null)).then((d) => {
          if (d && d.app === 'Tishora') {
            this.localShell = true;
            this.shellInfo = d;
            S.set('shell.local', true);
            if (NP.bus) NP.bus.emit('providers');
          }
        }).catch(() => {});
      } catch (e) {}
    },
    /* Отправить окно назад в оболочку приложения (только Tishora.exe). */
    titlebar(cmd) {
      try {
        if (window.pywebview && window.pywebview.api && typeof window.pywebview.api.window_cmd === 'function') {
          window.pywebview.api.window_cmd(cmd);
          return true;
        }
      } catch (e) {}
      return false;
    },
    /* Сервисы, через которые пользователь реально может слушать музыку. Демо-каталога нет. */
    connectedIds() {
      return ['spotify', 'yandex', 'vk'].filter((id) => {
        const st = this.state[id];
        if (st && st.connected) return true;
        const cfg = this.cfg[id] || {};
        return !!(cfg.token || cfg.accessToken);
      });
    },
    hasConnected() { return this.connectedIds().length > 0; },
    meta(id) { return NP.PROVIDERS_META[id]; },
    status(id) {
      const st = this.state[id] || {};
      const meta = this.meta(id) || {};
      if (st.error) return { connected: !!st.connected, live: false, label: 'Ошибка', detail: st.error, error: true };
      if (st.connected) return { connected: true, live: st.live, label: st.user ? (st.user.name || st.user.login) : 'Подключено', detail: st.live ? 'Синхронизировано' : 'Готово к синхронизации' };
      return { connected: false, live: false, label: 'Не подключено', detail: meta.tag || '' };
    },
    save(id, cfg) {
      this.cfg[id] = Object.assign({}, this.cfg[id], cfg);
      S.set('provider.' + id, this.cfg[id]);
    },
    disconnect(id) {
      if (!this.state[id]) return;
      const prev = this.cfg[id] || {};
      const keep = {};
      if (id === 'yandex' || id === 'vk') {
        if (prev.proxy) keep.proxy = prev.proxy;
      }
      if (id === 'spotify' && prev.clientId) keep.clientId = prev.clientId;
      this.cfg[id] = keep;
      this.state[id] = { connected: false, live: false, user: null, error: null, imported: null, lastSync: 0 };
      if (Object.keys(keep).length) S.set('provider.' + id, keep); else S.del('provider.' + id);
      S.del('provider.' + id + '.imported');
      S.del('provider.' + id + '.synced');
      if (id === 'yandex') S.del('yandex.pkce');
      NP.liveTracks = NP.liveTracks.filter((t) => t.provider !== id);
      NP.bus.emit('providers');
      NP.toast('Сервис отключён', { type: 'info', sub: this.meta(id).name });
    },
    setImported(id, imported) {
      this.state[id].imported = imported;
      this.state[id].connected = true;
      this.state[id].user = imported.user || this.state[id].user;
      this.state[id].error = null;
      S.set('provider.' + id + '.imported', imported);
      S.set('provider.' + id + '.synced', Date.now());
      NP.liveTracks = NP.liveTracks.filter((t) => t.provider !== id);
      if (imported.tracks) NP.liveTracks.push(...imported.tracks);
      NP.bus.emit('providers');
    },

    /* -------------------------------------------------------------- Spotify */
    spotifyFriendlyError(e) {
      const msg = String((e && e.message) || e || '');
      if (/Failed to fetch|NetworkError|Load failed|Network request failed/i.test(msg)) return 'Не удалось связаться со Spotify. Проверьте подключение к интернету.';
      if (/invalid_grant/.test(msg)) return 'Сессия или код входа Spotify устарели. Нажмите «Войти через Spotify» ещё раз.';
      if (/^HTTP 429\b/.test(msg)) return 'Слишком много запросов к Spotify. Подождите немного и повторите.';
      /* С 2026 года Spotify в личном (Personal) тарифе разработчика разрешает Web API
         только владельцу приложения с активной подпиской Spotify Premium. */
      if (/premium subscription required|active premium/i.test(msg)) return 'Spotify разрешает API только владельцу приложения с активной подпиской Spotify Premium. Оформите Premium на аккаунте, где создано приложение, и нажмите «Синхронизировать» ещё раз.';
      if (/not registered|may not be registered/i.test(msg)) return 'Этот аккаунт Spotify не добавлен в приложение. В Spotify Developer Dashboard откройте приложение → User Management и добавьте аккаунт (до 5 пользователей).';
      if (/^HTTP 400\b/.test(msg)) return 'Spotify отклонил запрос. Проверьте Client ID и Redirect URI в настройках приложения Spotify.';
      if (/^HTTP 401\b|^HTTP 403\b/.test(msg)) return 'Spotify отклонил запрос. Проверьте Client ID, Redirect URI или войдите заново.';
      if (/^HTTP 5\d\d\b/.test(msg)) return 'Сервис Spotify временно недоступен. Попробуйте ещё раз чуть позже.';
      return msg || 'Неизвестная ошибка';
    },
    spotifyClientId() {
      const cfg = this.cfg.spotify || {};
      return String((cfg.clientId || NP.SPOTIFY_CLIENT_ID || '')).trim();
    },
    /* В тестовом режиме оболочки (TISHORA_SPOTIFY_AUTH_URL=test) запросы идут на локальные
       заглушки launcher.py — так автотесты проверяют весь вход целиком, без аккаунта Spotify. */
    spotifyBase() {
      return (this.shellInfo && this.shellInfo.spotifyTest) ? (location.origin + '/__tishora/spotify-test') : SPOTIFY_API;
    },
    spotifyTokenUrl() {
      return (this.shellInfo && this.shellInfo.spotifyTest) ? (location.origin + '/__tishora/spotify-test/api/token') : SPOTIFY_TOKEN;
    },
    spotifyApiUrl(path) {
      if (/^https?:\/\//i.test(path)) {
        if (this.shellInfo && this.shellInfo.spotifyTest) {
          try {
            const localTest = location.origin + '/__tishora/spotify-test';
            if (path.indexOf(localTest) === 0) return path;
            const u = new URL(path);
            return localTest + '/v1' + u.pathname.replace(/^\/v1/, '') + u.search;
          } catch (e) {}
        }
        return path;
      }
      return this.spotifyBase() + '/v1' + path;
    },
    spotifyClearToken() {
      const cfg = this.cfg.spotify || {};
      delete cfg.token;
      delete cfg.accessToken;
      delete cfg.expiresAt;
      this.cfg.spotify = cfg;
      if (Object.keys(cfg).length) S.set('provider.spotify', cfg); else S.del('provider.spotify');
      if (this.state.spotify) { this.state.spotify.connected = false; this.state.spotify.live = false; }
      NP.bus.emit('providers');
    },
    async spotifyApi(path, opts = {}) {
      await this.spotifyEnsure();
      const url = this.spotifyApiUrl(path);
      const call = () => {
        const cfg = this.cfg.spotify || {};
        const token = cfg.accessToken || cfg.token;
        return request(url, Object.assign({}, opts, {
          headers: Object.assign({ Authorization: 'Bearer ' + token }, opts.headers || {}),
        }));
      };
      try {
        return await call();
      } catch (e) {
        /* Токен мог истечь раньше срока (например, после перезапуска или на другом устройстве):
           один раз продлеваем его и повторяем запрос. */
        if (/^HTTP 401\b/.test(String((e && e.message) || e)) && (this.cfg.spotify || {}).refreshToken) {
          await this.refreshSpotify();
          return await call();
        }
        throw e;
      }
    },
    async refreshSpotify() {
      const cfg = this.cfg.spotify || {};
      if (!cfg.refreshToken) throw new Error('Нет refresh token');
      const clientId = this.spotifyClientId();
      const body = new URLSearchParams({ grant_type: 'refresh_token', refresh_token: cfg.refreshToken, client_id: clientId });
      let data;
      try {
        data = await request(this.spotifyTokenUrl(), { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: body.toString() });
      } catch (e) {
        throw new Error(this.spotifyFriendlyError(e));
      }
      if (!data || !data.access_token) throw new Error('Spotify не вернул новый токен. Войдите через Spotify заново.');
      this.save('spotify', {
        accessToken: data.access_token,
        expiresAt: Date.now() + (data.expires_in || 3600) * 1000,
        refreshToken: data.refresh_token || cfg.refreshToken,
      });
      if (this.state.spotify) { this.state.spotify.error = null; }
      return data;
    },
    async spotifyEnsure() {
      const cfg = this.cfg.spotify || {};
      if (!cfg.accessToken && !cfg.token && !cfg.refreshToken) throw new Error('Войдите через Spotify или укажите access token');
      if (cfg.refreshToken && cfg.expiresAt && Date.now() > cfg.expiresAt - 120000) {
        await this.refreshSpotify();
      } else if (!cfg.refreshToken && cfg.expiresAt && Date.now() >= cfg.expiresAt) {
        throw new Error('Сессия Spotify истекла — войдите через Spotify заново');
      }
    },
    async spotifyLogin() {
      const clientId = this.spotifyClientId();
      if (!clientId) throw new Error('Сначала укажите Client ID приложения Spotify');
      const redirectUri = this.redirectUri();
      if (!redirectUri || location.protocol === 'file:') throw new Error('Вход через Spotify не работает с file:// — откройте Tishora.exe или сайт по http(s)');
      const verifier = randomString(64);
      const challenge = await pkceChallenge(verifier);
      const state = randomString(16);
      S.set('spotify.pkce', { verifier, state, ts: Date.now(), clientId, redirectUri });
      const params = new URLSearchParams({
        client_id: clientId, response_type: 'code', redirect_uri: redirectUri,
        code_challenge_method: 'S256', code_challenge: challenge, state,
        scope: SPOTIFY_SCOPES, show_dialog: 'false',
      });
      const url = 'https://accounts.spotify.com/authorize?' + params.toString();
      const api = window.pywebview && window.pywebview.api;
      if (api && typeof api.spotify_login === 'function') {
        /* Tishora.exe: отдельное встроенное окно входа, результат придёт событием tishora:spotify-login. */
        const res = await api.spotify_login(url);
        if (res && res.ok === false) {
          S.del('spotify.pkce');
          return { ok: false, error: String(res.error || 'Не удалось открыть окно входа Spotify') };
        }
        return { ok: true, pending: true };
      }
      return await this.spotifyPopupLogin(url, redirectUri);
    },
    async spotifyPopupLogin(url, redirectUri) {
      const w = 520, h = 760;
      let left = 0, top = 0;
      try {
        left = Math.max(0, (window.screenX || 0) + ((window.outerWidth || w) - w) / 2);
        top = Math.max(0, (window.screenY || 0) + ((window.outerHeight || h) - h) / 2);
      } catch (e) {}
      let popup = null;
      try {
        popup = window.open(url, 'tishora-spotify-login', 'popup=yes,width=' + w + ',height=' + h + ',left=' + Math.round(left) + ',top=' + Math.round(top));
      } catch (e) { popup = null; }
      if (!popup) {
        /* Всплывающее окно заблокировано — входим через перенаправление на этой же вкладке. */
        NP.toast('Открываем страницу входа Spotify…', { type: 'info', sub: 'Всплывающее окно было заблокировано браузером' });
        location.href = url;
        return { ok: true, redirected: true };
      }
      try { popup.focus(); } catch (e) {}
      const origin = location.origin;
      const expectedPath = (() => { try { return new URL(redirectUri, origin).pathname.replace(/\/+$/, '') || '/'; } catch (e) { return '/'; } })();
      const started = Date.now();
      while (Date.now() - started < 10 * 60 * 1000) {
        await new Promise((r) => setTimeout(r, 350));
        if (popup.closed) { S.del('spotify.pkce'); return { ok: false, cancelled: true }; }
        let href = '';
        /* Пока окно на accounts.spotify.com, доступ к location закрыт политикой доменов — ждём. */
        try { href = String(popup.location.href || ''); } catch (e) { continue; }
        if (!href || href === 'about:blank') continue;
        let u;
        try { u = new URL(href); } catch (e) { continue; }
        if (u.origin !== origin) continue;
        if ((u.pathname.replace(/\/+$/, '') || '/') !== expectedPath) continue;
        const q = u.searchParams;
        const raw = { code: q.get('code') || '', state: q.get('state') || '', error: q.get('error') || '', errorDescription: q.get('error_description') || '' };
        if (!raw.code && !raw.error) continue;
        try { popup.close(); } catch (e) {}
        return await this.spotifyFinishLogin(raw);
      }
      try { popup.close(); } catch (e) {}
      S.del('spotify.pkce');
      return { ok: false, error: 'Время ожидания входа истекло — попробуйте ещё раз' };
    },
    async spotifyExchange(code, saved) {
      const cfg = this.cfg.spotify || {};
      const clientId = saved.clientId || cfg.clientId || this.spotifyClientId();
      const redirectUri = saved.redirectUri || this.redirectUri();
      const body = new URLSearchParams({
        grant_type: 'authorization_code', code, redirect_uri: redirectUri,
        client_id: clientId, code_verifier: saved.verifier,
      });
      let data;
      try {
        data = await request(this.spotifyTokenUrl(), { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: body.toString() });
      } catch (e) {
        throw new Error(this.spotifyFriendlyError(e));
      }
      if (!data || !data.access_token) throw new Error('Spotify не вернул токен доступа. Попробуйте войти ещё раз.');
      this.save('spotify', {
        clientId, accessToken: data.access_token, refreshToken: data.refresh_token || cfg.refreshToken || '',
        expiresAt: Date.now() + (data.expires_in || 3600) * 1000, scope: data.scope || SPOTIFY_SCOPES, connected: true,
      });
      /* Ручной токен больше не нужен: работаем через выданный OAuth-токен и refresh token. */
      delete this.cfg.spotify.token;
      S.set('provider.spotify', this.cfg.spotify);
    },
    /* Общая точка завершения входа: из всплывающего окна, после перенаправления
       или из встроенного окна Tishora.exe (событие tishora:spotify-login). */
    async spotifyFinishLogin(raw) {
      raw = raw || {};
      if (raw.error) {
        S.del('spotify.pkce');
        const cancelled = raw.error === 'access_denied' || raw.error === 'cancelled';
        if (cancelled) NP.toast('Вход через Spotify отменён', { type: 'info', sub: 'Окно входа закрыто' });
        else NP.toast('Не удалось войти в Spotify', { type: 'error', sub: String(raw.errorDescription || raw.error) });
        return { ok: false, cancelled, error: raw.error };
      }
      const saved = S.get('spotify.pkce', null);
      if (!raw.code || !saved || raw.state !== saved.state) {
        S.del('spotify.pkce');
        NP.toast('Не удалось войти в Spotify', { type: 'error', sub: 'Сессия входа устарела — нажмите «Войти через Spotify» ещё раз' });
        return { ok: false, error: 'OAuth: неверный state' };
      }
      try {
        await this.spotifyExchange(raw.code, saved);
        S.del('spotify.pkce');
        NP.toast('Spotify подключён', { type: 'success', sub: 'Импортируем любимые треки и плейлисты…' });
        let syncError = null;
        try { await this.syncSpotify(); } catch (e) { syncError = String((e && e.message) || e); NP.toast('Вход выполнен, но синхронизация не удалась', { type: 'info', sub: syncError }); }
        return { ok: true, syncError };
      } catch (e) {
        S.del('spotify.pkce');
        const msg = this.spotifyFriendlyError(e);
        NP.toast('Не удалось войти в Spotify', { type: 'error', sub: msg });
        return { ok: false, error: msg };
      }
    },
    async spotifyCallback() {
      const q = new URLSearchParams(location.search);
      const raw = { code: q.get('code') || '', state: q.get('state') || '', error: q.get('error') || '', errorDescription: q.get('error_description') || '' };
      const res = await this.spotifyFinishLogin(raw);
      try { history.replaceState({}, document.title, location.pathname + '#/integrations'); } catch (e) {}
      return !!res.ok;
    },
    async spotifyVerify() {
      const me = await this.spotifyApi('/me');
      this.state.spotify.connected = true;
      this.state.spotify.error = null;
      this.state.spotify.user = { name: me.display_name || me.id, id: me.id, avatar: me.images && me.images[0] && me.images[0].url, product: me.product || '' };
      NP.bus.emit('providers');
      return me;
    },
    mapSpotifyTrack(t) {
      if (!t || t.is_local) return null;
      const images = (t.album && t.album.images) || [];
      return {
        id: 'spotify:' + t.id, provider: 'spotify', providerId: t.id,
        title: t.name, artist: (t.artists || []).map((a) => a.name).join(', ') || 'Spotify',
        album: (t.album && t.album.name) || '', cover: (images[0] && images[0].url) || (images[1] && images[1].url) || 'assets/logo.svg?v=4',
        duration: (t.duration_ms || 0) / 1000, src: t.preview_url || null,
        externalUrl: (t.external_urls && t.external_urls.spotify) || null,
        year: t.album && t.album.release_date ? parseInt(t.album.release_date.slice(0, 4), 10) : null,
        colors: ['#1DB954', '#0b6b35'], playable: !!t.preview_url,
      };
    },
    async spotifySearch(q) {
      try {
        const data = await this.spotifyApi('/search?type=track&limit=24&q=' + encodeURIComponent(q));
        return ((data.tracks && data.tracks.items) || []).map((t) => this.mapSpotifyTrack(t)).filter(Boolean);
      } catch (e) {
        throw new Error(this.spotifyFriendlyError(e));
      }
    },
    async syncSpotify() {
      try {
        const me = await this.spotifyVerify();
        const imported = { user: { name: me.display_name || me.id, id: me.id, avatar: me.images && me.images[0] && me.images[0].url, product: me.product || '' }, tracks: [], playlists: [] };
        const seen = new Set();
        const add = (t) => { if (t && !seen.has(t.id)) { seen.add(t.id); imported.tracks.push(t); } };
        /* Любимые треки: до 6 страниц по 50 = 300 треков. */
        try {
          let url = '/me/tracks?limit=50';
          let pages = 0;
          while (url && pages < 6) {
            const liked = await this.spotifyApi(url);
            (liked.items || []).forEach((i) => add(this.mapSpotifyTrack(i.track)));
            url = liked.next || null;
            pages += 1;
          }
        } catch (e) { console.warn('spotify liked', e); }
        /* Плейлисты: до 100 в списке, у первых 12 импортируем до 200 треков. */
        let pls = [];
        try {
          let url = '/me/playlists?limit=50';
          let pages = 0;
          while (url && pages < 2) {
            const chunk = await this.spotifyApi(url);
            pls = pls.concat(chunk.items || []);
            url = chunk.next || null;
            pages += 1;
          }
        } catch (e) { console.warn('spotify playlists', e); }
        for (const pl of pls.slice(0, 12)) {
          try {
            const tracks = [];
            let url = '/playlists/' + encodeURIComponent(pl.id) + '/tracks?limit=100';
            let pages = 0;
            while (url && pages < 2) {
              const full = await this.spotifyApi(url);
              (full.items || []).map((i) => i.track).filter(Boolean).forEach((t) => { const m = this.mapSpotifyTrack(t); if (m) tracks.push(m); });
              url = full.next || null;
              pages += 1;
            }
            tracks.forEach(add);
            imported.playlists.push({
              id: 'spotify:pl:' + pl.id, provider: 'spotify', title: pl.name,
              description: pl.description || '', trackIds: tracks.map((t) => t.id),
              colors: ['#1DB954', '#0b3d22'], externalUrl: pl.external_urls && pl.external_urls.spotify,
              cover: (pl.images && pl.images[0] && pl.images[0].url) || null,
            });
          } catch (e) { console.warn('spotify playlist', pl.name, e); }
        }
        imported.live = true;
        this.setImported('spotify', imported);
        this.state.spotify.live = true;
        this.state.spotify.connected = true;
        this.state.spotify.error = null;
        NP.bus.emit('providers');
        return imported;
      } catch (e) {
        const msg = this.spotifyFriendlyError(e);
        this.state.spotify.error = msg;
        this.state.spotify.connected = !!(this.cfg.spotify.accessToken || this.cfg.spotify.refreshToken);
        NP.bus.emit('providers');
        throw new Error(msg);
      }
    },

    /* -------------------------------------------------------------- Yandex */
    proxyUrl(url) {
      const cfg = this.cfg.yandex || {};
      const p = (cfg.proxy || '').trim();
      if (p) {
        if (p.includes('{url}')) return p.replace('{url}', encodeURIComponent(url));
        if (p.includes('?')) return p + (p.endsWith('=') ? '' : '=') + encodeURIComponent(url);
        return p.replace(/\/$/, '') + '/' + encodeURIComponent(url);
      }
      if (this.localShell) return this.localProxy(url);
      return url;
    },
    yandexUrl(path) {
      return this.proxyUrl('https://api.music.yandex.net' + path);
    },
    async yandexEnsure() {
      const cfg = this.cfg.yandex || {};
      if (!cfg.token) throw new Error('Войдите через Яндекс или укажите OAuth-токен');
      if (!cfg.expiresAt) return;
      if (cfg.refreshToken && Date.now() > cfg.expiresAt - 120000) {
        try { await this.refreshYandex(); } catch (e) {
          if (Date.now() >= cfg.expiresAt) throw new Error('Сессия Яндекса истекла — войдите через Яндекс заново');
        }
      } else if (Date.now() >= cfg.expiresAt) {
        throw new Error('Сессия Яндекса истекла — войдите через Яндекс заново');
      }
    },
    async refreshYandex() {
      const cfg = this.cfg.yandex || {};
      if (!cfg.refreshToken) throw new Error('Нет refresh token');
      const body = new URLSearchParams({
        grant_type: 'refresh_token', refresh_token: cfg.refreshToken,
        client_id: YANDEX_MUSIC_CLIENT_ID, client_secret: YANDEX_MUSIC_CLIENT_SECRET,
      });
      const data = await request(YANDEX_TOKEN, { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: body.toString() });
      if (!data || !data.access_token) throw new Error((data && data.error_description) || 'Не удалось обновить токен');
      this.save('yandex', {
        token: data.access_token, refreshToken: data.refresh_token || cfg.refreshToken,
        expiresAt: data.expires_in ? Date.now() + data.expires_in * 1000 : 0,
      });
      return data;
    },

    /* Вход по коду устройства (OAuth Device Flow). Пароль вводится только на ya.ru/device;
       client_id/client_secret принадлежат официальному клиенту Яндекс Музыки — токены
       сторонних OAuth-приложений API Музыки не принимает. */
    yandexOAuthPost(url, params) {
      const ctrl = new AbortController();
      const timer = setTimeout(() => ctrl.abort(), 15000);
      return fetch(url, {
        method: 'POST', signal: ctrl.signal,
        headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
        body: new URLSearchParams(params).toString(),
      }).then(async (res) => {
        let data = {};
        try { data = (await res.json()) || {}; } catch (e) {}
        return { ok: res.ok, status: res.status, data };
      }).finally(() => clearTimeout(timer));
    },
    yandexDeviceId() {
      let id = S.get('yandex.deviceId', '');
      if (!id) {
        const arr = new Uint8Array(12);
        crypto.getRandomValues(arr);
        id = 'tishora-' + Array.from(arr).map((b) => b.toString(16).padStart(2, '0')).join('');
        S.set('yandex.deviceId', id);
      }
      return id;
    },
    async yandexDeviceStart() {
      let res;
      try {
        res = await this.yandexOAuthPost(YANDEX_DEVICE_CODE, {
          client_id: YANDEX_MUSIC_CLIENT_ID, device_id: this.yandexDeviceId(), device_name: 'Tishora',
        });
      } catch (e) {
        const msg = String((e && e.message) || e);
        if (/Failed to fetch|NetworkError|Load failed|Network request failed|abort/i.test(msg)) {
          throw new Error('Не удалось связаться с oauth.yandex.ru. Проверьте подключение к интернету и повторите попытку.');
        }
        throw e;
      }
      const d = res.data || {};
      if (!res.ok || !d.device_code || !d.user_code) {
        throw new Error('Яндекс не выдал код устройства: ' + (d.error_description || d.error || ('HTTP ' + res.status)));
      }
      return {
        deviceCode: d.device_code,
        userCode: String(d.user_code),
        verificationUrl: d.verification_url || YANDEX_DEVICE_URL,
        interval: Math.max(1, parseInt(d.interval, 10) || 5),
        expiresIn: Math.max(30, parseInt(d.expires_in, 10) || 300),
        startedAt: Date.now(),
      };
    },
    async yandexDevicePoll(device) {
      const res = await this.yandexOAuthPost(YANDEX_TOKEN, {
        grant_type: 'device_code', code: device.deviceCode,
        client_id: YANDEX_MUSIC_CLIENT_ID, client_secret: YANDEX_MUSIC_CLIENT_SECRET,
      });
      const d = res.data || {};
      if (res.ok && d.access_token) return { status: 'ok', data: d };
      const err = String(d.error || '');
      if (err === 'authorization_pending') return { status: 'pending' };
      if (err === 'slow_down') return { status: 'slow_down', interval: d.interval };
      if (err === 'expired_token') return { status: 'expired' };
      if (err === 'access_denied') return { status: 'denied' };
      return { status: 'error', message: d.error_description || err || ('HTTP ' + res.status) };
    },
    async yandexApplyToken(data) {
      const expiresAt = data.expires_in ? Date.now() + Number(data.expires_in) * 1000 : 0;
      this.save('yandex', {
        method: 'device', oauth: true, connected: true,
        token: data.access_token, refreshToken: data.refresh_token || '',
        expiresAt,
      });
      this.state.yandex.connected = true;
      this.state.yandex.error = null;
      if (!this.state.yandex.user) this.state.yandex.user = { name: 'Яндекс' };
      NP.bus.emit('providers');
      return { expiresAt };
    },
    /* Опрашивает /token, пока код не подтвердят на ya.ru/device.
       Возвращает { ok:true, syncError } или { ok:false, reason:'cancelled'|'expired'|'denied'|'error', message }. */
    async yandexDeviceComplete(device, opts = {}) {
      const stop = opts.shouldStop || (() => false);
      const emit = (s) => { if (opts.onStatus) { try { opts.onStatus(s); } catch (e) {} } };
      let interval = device.interval || 5;
      const expiresAt = (device.startedAt || Date.now()) + (device.expiresIn || 300) * 1000;
      let netFails = 0;
      const pause = async (ms) => {
        const until = Date.now() + ms;
        while (Date.now() < until) {
          if (stop()) return false;
          await new Promise((r) => setTimeout(r, Math.min(150, Math.max(10, until - Date.now()))));
        }
        return !stop();
      };
      while (!stop()) {
        if (Date.now() >= expiresAt) return { ok: false, reason: 'expired' };
        emit({ state: 'waiting', expiresAt, interval });
        const okWait = await pause(Math.min(interval * 1000, expiresAt - Date.now()));
        if (!okWait) break;
        if (Date.now() >= expiresAt) return { ok: false, reason: 'expired' };
        let r;
        try {
          r = await this.yandexDevicePoll(device);
        } catch (e) {
          netFails += 1;
          if (netFails >= 3) return { ok: false, reason: 'error', message: 'Не удалось связаться с oauth.yandex.ru. Проверьте подключение к интернету.' };
          emit({ state: 'retry', expiresAt, interval });
          continue;
        }
        netFails = 0;
        if (r.status === 'pending') { emit({ state: 'pending', expiresAt, interval }); continue; }
        if (r.status === 'slow_down') {
          interval = Math.max(interval + 1, parseInt(r.interval, 10) || 0);
          emit({ state: 'slow_down', expiresAt, interval });
          continue;
        }
        if (r.status === 'expired') return { ok: false, reason: 'expired' };
        if (r.status === 'denied') return { ok: false, reason: 'denied' };
        if (r.status === 'error') return { ok: false, reason: 'error', message: r.message };
        if (r.status === 'ok') {
          if (stop()) break;
          await this.yandexApplyToken(r.data);
          emit({ state: 'ok', expiresAt });
          let syncError = null;
          try { await this.syncYandex(); } catch (e) { syncError = String((e && e.message) || e); }
          return { ok: true, syncError };
        }
      }
      return { ok: false, reason: 'cancelled' };
    },
    async oauthCallback() {
      /* Всплывающее окно входа Spotify загружает эту же страницу после редиректа:
         код из него забирает и обменивает основное окно, поэтому окну-попапу вход не нужен. */
      if (window.opener) return false;
      const q = new URLSearchParams(location.search);
      if (!q.get('code') && !q.get('error')) return false;
      const sp = S.get('spotify.pkce', null);
      if (sp) return this.spotifyCallback();
      try { history.replaceState({}, document.title, location.pathname + '#/integrations'); } catch (e) {}
      NP.toast('Не удалось завершить вход', { type: 'error', sub: q.get('error_description') || 'Сессия входа истекла — попробуйте ещё раз' });
      return false;
    },
    async yandexApi(path) {
      await this.yandexEnsure();
      const cfg = this.cfg.yandex || {};
      const viaProxy = this.localShell || !!(cfg.proxy || '').trim();
      try {
        return await request(this.yandexUrl(path), { headers: { Authorization: 'OAuth ' + cfg.token, 'Accept-Language': 'ru' } });
      } catch (e) {
        const msg = String((e && e.message) || e);
        if (/Failed to fetch|NetworkError|Load failed|Network request failed/i.test(msg)) {
          throw new Error(viaProxy
            ? 'Не удалось связаться с API Яндекс Музыки. Проверьте подключение к интернету и повторите попытку.'
            : 'Яндекс API недоступен из браузера (CORS). В приложении Tishora прокси уже встроен, а на сайте укажите CORS-прокси в карточке интеграции.');
        }
        if (/^HTTP 451\b/.test(msg)) {
          throw new Error('Яндекс Музыка недоступна из вашей сети (HTTP 451). Если включён VPN, отключите его или выберите российский сервер.');
        }
        if (/^HTTP 401\b/.test(msg)) {
          throw new Error('Яндекс Музыка не приняла токен (HTTP 401). Войдите через Яндекс заново.');
        }
        if (/^HTTP 403\b/.test(msg)) {
          throw new Error('Доступ к API Яндекс Музыки запрещён (HTTP 403). Проверьте CORS-прокси или войдите через Яндекс заново.');
        }
        if ((cfg.proxy || '').trim() && /^HTTP 5\d\d\b/.test(msg)) {
          throw new Error('CORS-прокси не отвечает (' + msg.split(' — ')[0] + '). Проверьте адрес прокси в карточке интеграции.');
        }
        throw e;
      }
    },
    mapYandexTrack(t) {
      if (!t) return null;
      const artists = (t.artists || []).map((a) => a.name).filter(Boolean).join(', ');
      const albums = t.albums || [];
      let cover = 'assets/logo.svg?v=4';
      if (t.coverUri) cover = 'https://' + t.coverUri.replace('%%', '400x400');
      else if (albums[0] && albums[0].coverUri) cover = 'https://' + albums[0].coverUri.replace('%%', '400x400');
      return {
        id: 'yandex:' + t.id, provider: 'yandex', providerId: String(t.id),
        title: t.title || 'Без названия', artist: artists || 'Яндекс Музыка',
        album: (albums[0] && albums[0].title) || '', cover,
        duration: (t.durationMs || 0) / 1000, src: null,
        externalUrl: t.id ? 'https://music.yandex.ru/album/' + ((albums[0] && albums[0].id) || '') + '/track/' + t.id : null,
        year: t.year || null, colors: ['#FFCC00', '#8a6d00'], playable: true,
      };
    },
    async yandexDownloadInfo(trackId) {
      const data = await this.yandexApi('/tracks/' + encodeURIComponent(trackId) + '/download-info');
      const list = (data && data.result) || [];
      if (!Array.isArray(list) || !list.length) throw new Error('Яндекс не вернул варианты потока для этого трека');
      const score = (x) => (x.bitrateInKbps || 0) + ((x.codec || '') === 'mp3' ? 10000 : 0) + (x.preview ? 0 : 100000);
      return list.slice().sort((a, b) => score(b) - score(a))[0];
    },
    /* Прямая ссылка на MP3: download-info → JSON/XML с подписью → get-mp3. */
    async resolveYandexStream(track) {
      if (!track || track.provider !== 'yandex') return null;
      const fresh = track._streamUrl && track._streamAt && Date.now() - track._streamAt < 10 * 60 * 1000;
      if (fresh) { track.src = track._streamUrl; return track._streamUrl; }
      let info;
      try {
        info = await this.yandexDownloadInfo(track.providerId);
      } catch (e) {
        const msg = String((e && e.message) || e);
        if (/HTTP 403\b/.test(msg)) {
          throw new Error('Яндекс не разрешил воспроизведение (HTTP 403). Возможно, трек доступен только с подпиской Яндекс Плюс.');
        }
        if (/HTTP 404\b/.test(msg)) {
          throw new Error('Трек не найден в Яндекс Музыке (HTTP 404). Возможно, он удалён или недоступен в вашем регионе.');
        }
        throw e;
      }
      let infoUrl = String(info.downloadInfoUrl || '');
      if (!infoUrl) throw new Error('Яндекс не вернул ссылку на поток трека');
      if (infoUrl.indexOf('http://') === 0) infoUrl = 'https://' + infoUrl.slice(7);
      infoUrl += (infoUrl.includes('?') ? '&' : '?') + 'format=json';
      let text;
      try {
        text = await request(this.proxyUrl(infoUrl), { timeout: 20000 });
      } catch (e) {
        const msg = String((e && e.message) || e);
        if (/Failed to fetch|NetworkError|Load failed|Network request failed/i.test(msg)) {
          const cfg = this.cfg.yandex || {};
          throw new Error(this.localShell || (cfg.proxy || '').trim()
            ? 'Не удалось загрузить поток Яндекс Музыки. Проверьте подключение к интернету и повторите попытку.'
            : 'Яндекс не отдаёт поток в браузере (CORS). Укажите CORS-прокси в карточке интеграции или используйте Tishora.exe.');
        }
        if (/^HTTP 451\b/.test(msg)) throw new Error('Яндекс Музыка недоступна из вашей сети (HTTP 451). Если включён VPN, отключите его или выберите российский сервер.');
        if (/^HTTP 401\b/.test(msg)) throw new Error('Яндекс Музыка не приняла токен (HTTP 401). Войдите через Яндекс заново.');
        if (/^HTTP 403\b/.test(msg)) throw new Error('Яндекс не разрешил воспроизведение (HTTP 403). Возможно, трек доступен только с подпиской Яндекс Плюс.');
        throw e;
      }
      let d = (text && typeof text === 'object') ? text : null;
      if (!d) {
        try { d = JSON.parse(text); } catch (e) { /* XML */ }
      }
      if (d && typeof d === 'object' && d.result && typeof d.result === 'object') d = d.result;
      if (!d || typeof d !== 'object' || !d.host) {
        try {
          const doc = new DOMParser().parseFromString(String(text), 'text/xml');
          const tag = (n) => { const el = doc.getElementsByTagName(n)[0]; return el ? el.textContent : ''; };
          d = { host: tag('host'), path: tag('path'), ts: tag('ts'), s: tag('s') };
        } catch (e) { d = null; }
      }
      if (!d || !d.host || !d.path || d.ts == null || d.s == null || d.s === '') {
        throw new Error('Яндекс вернул некорректную ссылку на поток. Попробуйте ещё раз.');
      }
      const sign = md5hex(YANDEX_SIGN_SALT + String(d.path).slice(1) + d.s);
      const direct = 'https://' + d.host + '/get-mp3/' + sign + '/' + d.ts + d.path;
      track._streamUrl = direct;
      track._streamAt = Date.now();
      track.src = direct;
      track._preview = !!info.preview;
      if (info.preview && !track._previewNotified && !this._silent) {
        track._previewNotified = true;
        NP.toast('Яндекс отдал только предпросмотр', { type: 'info', sub: 'Полная версия — с подпиской Яндекс Плюс' });
      }
      return direct;
    },
    async yandexVerify() {
      const data = await this.yandexApi('/account/status');
      const acc = (data.result && data.result.account) || {};
      if (!acc.uid) {
        throw new Error('Яндекс не подтвердил вход в Музыку. Нажмите «Войти через Яндекс» и подтвердите новый код.');
      }
      this.state.yandex.connected = true;
      this.state.yandex.user = { name: acc.displayName || acc.login || 'Аккаунт', login: acc.login, id: acc.uid, avatar: acc.avatarUrl };
      NP.bus.emit('providers');
      return { data, acc };
    },
    async yandexSearch(q) {
      const data = await this.yandexApi('/search?text=' + encodeURIComponent(q) + '&type=all&page=0&nocorrect=false');
      const raw = data.result && data.result.tracks;
      const list = (raw && (raw.results || raw)) || [];
      return (Array.isArray(list) ? list : []).map((t) => this.mapYandexTrack(t)).filter(Boolean);
    },
    async syncYandex() {
      try {
        const { acc } = await this.yandexVerify();
        const uid = acc.uid;
        const imported = { user: this.state.yandex.user, tracks: [], playlists: [] };
        const seen = new Set();
        const add = (t) => { if (t && !seen.has(t.id)) { seen.add(t.id); imported.tracks.push(t); } };
        /* Список плейлистов обязателен: если API вернул 451/401 или CORS-ошибку, показываем её,
           а не «пустую» синхронизацию. Ошибки отдельных плейлистов не срывают импорт. */
        const pls = (await this.yandexApi('/users/' + uid + '/playlists/list')).result || [];
        for (const p of pls.slice(0, 8)) {
          try {
            const full = await this.yandexApi('/users/' + uid + '/playlists/' + p.kind + '?rich=false');
            const list = ((full.result && full.result.tracks) || []).map((x) => x.track || x).map((t) => this.mapYandexTrack(t)).filter(Boolean);
            list.forEach(add);
            imported.playlists.push({
              id: 'yandex:pl:' + p.kind, provider: 'yandex', title: p.title || 'Плейлист',
              description: p.description || '', trackIds: list.map((t) => t.id),
              colors: ['#FFCC00', '#6b5300'], cover: p.cover && p.cover.uri ? 'https://' + p.cover.uri.replace('%%', '400x400') : null,
              externalUrl: 'https://music.yandex.ru/users/' + (acc.login || uid) + '/playlists/' + p.kind,
            });
          } catch (e) { console.warn('yandex playlist', e); }
        }
        imported.live = true;
        this.setImported('yandex', imported);
        this.state.yandex.live = true;
        this.state.yandex.error = null;
        NP.bus.emit('providers');
        return imported;
      } catch (e) {
        this.state.yandex.error = String((e && e.message) || e);
        this.state.yandex.connected = !!this.cfg.yandex.token;
        this.state.yandex.live = false;
        NP.bus.emit('providers');
        throw e;
      }
    },

    /* -------------------------------------------------------------- VK Музыка */
    /* VK не отдаёт сторонним приложениям отдельный OAuth для Музыки, поэтому вход идёт
       через официальное приложение «VK Музыка» (client_id 6767438): Tishora получает
       токен из ссылки после входа — в exe окно входа встроено, в браузере ссылка вставляется
       вручную. Запросы идут на api.vk.ru/method/<method> через прокси. */
    parseVkToken(input) {
      let text = String(input || '').trim();
      if (!text) return '';
      if (text.indexOf('access_token=') >= 0) {
        const m = text.match(/[#?&]access_token=([^&#\s]+)/);
        if (m) {
          try { text = decodeURIComponent(m[1]); } catch (e) { text = m[1]; }
        }
      }
      text = text.replace(/^Bearer\s+/i, '').trim();
      return text;
    },
    vkProxyUrl(url) {
      const cfg = this.cfg.vk || {};
      const p = (cfg.proxy || '').trim();
      if (p) {
        if (p.includes('{url}')) return p.replace('{url}', encodeURIComponent(url));
        if (p.includes('?')) return p + (p.endsWith('=') ? '' : '=') + encodeURIComponent(url);
        return p.replace(/\/$/, '') + '/' + encodeURIComponent(url);
      }
      if (this.localShell) return this.localProxy(url);
      return url;
    },
    async vkApi(method, params) {
      const cfg = this.cfg.vk || {};
      const token = this.parseVkToken(cfg.token);
      if (!token) throw new Error('Укажите токен доступа VK');
      const modern = /^vk1\./.test(token);
      const qs = [];
      const add = (k, v) => { if (v !== undefined && v !== null && v !== '') qs.push(encodeURIComponent(k) + '=' + encodeURIComponent(String(v))); };
      add('v', /^catalog\./.test(method) ? '5.282' : '5.131');
      add('access_token', token);
      add('lang', 'ru');
      if (modern) add('client_id', VK_MOBILE_CLIENT_ID);
      Object.keys(params || {}).forEach((k) => add(k, params[k]));
      const raw = 'https://api.vk.ru/method/' + method + '?' + qs.join('&');
      let data;
      try {
        data = await request(this.vkProxyUrl(raw), { timeout: 20000 });
      } catch (e) {
        const msg = String((e && e.message) || e);
        if (/Failed to fetch|NetworkError|Load failed|Network request failed|abort/i.test(msg)) {
          if (this.localShell || (cfg.proxy || '').trim()) throw new Error('Не удалось связаться с VK API. Проверьте подключение к интернету и повторите попытку.');
          throw new Error('VK API не отдаёт CORS-заголовки: укажите CORS-прокси в карточке VK Музыки или используйте Tishora.exe.');
        }
        throw e;
      }
      if (typeof data === 'string') {
        try { data = JSON.parse(data); } catch (e) { throw new Error('VK вернул неожиданный ответ'); }
      }
      if (data && data.error) {
        const code = Number(data.error.error_code || 0);
        if (code === 5) throw new Error('Токен VK не подошёл или истёк. Получите новый токен и вставьте его в карточку VK Музыки.');
        if (code === 15) throw new Error('VK запретил доступ к аудио (Access denied). Нужен токен с доступом к VK Музыке — получите новый токен.');
        if (code === 6) throw new Error('Слишком много запросов к VK. Подождите минуту и повторите.');
        if (code === 14) throw new Error('VK запросил проверку капчей — повторите позже.');
        throw new Error('VK API: ' + (data.error.error_msg || ('ошибка ' + code)));
      }
      if (data && Object.prototype.hasOwnProperty.call(data, 'response')) return data.response;
      return data;
    },
    vkPhoto(thumb) {
      if (!thumb) return null;
      if (typeof thumb === 'string') return /^https?:\/\//.test(thumb) ? thumb : null;
      const keys = Object.keys(thumb).filter((k) => typeof thumb[k] === 'string' && /^https?:\/\//.test(thumb[k]));
      if (!keys.length) return null;
      const size = (k) => { const m = k.match(/(\d+)(?!.*\d)/); return m ? parseInt(m[1], 10) : 0; };
      keys.sort((a, b) => size(b) - size(a));
      return thumb[keys[0]];
    },
    vkUsableUrl(url) {
      const u = String(url || '');
      return /^https?:\/\//.test(u) && u.indexOf('audio_api_unavailable') < 0;
    },
    mapVkTrack(raw) {
      if (!raw || raw.id == null) return null;
      const ownerId = raw.owner_id != null ? raw.owner_id : raw.ownerId;
      if (ownerId == null) return null;
      const url = String(raw.url || raw.fileUrl || '');
      const playable = this.vkUsableUrl(url);
      const artist = raw.artist || ((raw.main_artists || []).map((a) => a && a.name).filter(Boolean).join(', ')) || 'VK Музыка';
      const cover = this.vkPhoto(raw.thumb) || this.vkPhoto(raw.album && raw.album.thumb) || 'assets/logo.svg?v=4';
      const fullId = ownerId + '_' + raw.id;
      const now = Date.now();
      return {
        id: 'vk:' + fullId, provider: 'vk', providerId: fullId, ownerId: ownerId, audioId: raw.id,
        accessKey: raw.access_key || (raw.album && raw.album.access_key) || '',
        title: raw.title || 'Без названия', artist: artist, album: (raw.album && raw.album.title) || '',
        cover: cover, duration: raw.duration || 0,
        src: playable ? url : null, _vkUrl: playable ? url : null, _streamUrl: playable ? url : null, _streamAt: playable ? now : 0,
        externalUrl: 'https://vk.com/audio?z=audio_' + fullId,
        colors: ['#7aa7f0', '#223353'], playable: playable, _vkFailed: false,
      };
    },
    mapVkPlaylist(raw) {
      if (!raw || raw.id == null) return null;
      const ownerId = raw.owner_id != null ? raw.owner_id : raw.ownerId;
      if (ownerId == null) return null;
      const key = ownerId + '_' + raw.id;
      const thumbs = Array.isArray(raw.thumbs) ? raw.thumbs : [];
      const cover = this.vkPhoto(raw.photo) || this.vkPhoto(thumbs[0]) || null;
      const orig = raw.original || {};
      return {
        id: 'vk:pl:' + key, provider: 'vk', _plId: raw.id, _plOwner: ownerId,
        _accessKey: raw.access_key || orig.access_key || '',
        title: raw.title || 'Плейлист', description: raw.description || '', trackIds: [],
        _count: Number(raw.count || 0), colors: ['#7aa7f0', '#1d2b47'], cover: cover,
        externalUrl: 'https://vk.com/music/playlist/' + key,
      };
    },
    async vkVerify() {
      const data = await this.vkApi('users.get', { fields: 'photo_100' });
      const u = Array.isArray(data) ? data[0] : (((data && (data.items || data.users)) || [])[0] || {});
      const uid = u.id || u.uid || null;
      this.state.vk.connected = true;
      this.state.vk.user = { name: [u.first_name, u.last_name].filter(Boolean).join(' ') || 'Аккаунт VK', id: uid, avatar: u.photo_100 || '' };
      this.vkUserId = uid;
      NP.bus.emit('providers');
      return { user: this.state.vk.user, uid: uid };
    },
    async vkSection(sectionId, maxPages) {
      const out = { audios: [], playlists: [] };
      let startFrom;
      const pages = Math.max(1, maxPages || 1);
      for (let page = 0; page < pages; page++) {
        const data = await this.vkApi('catalog.getSection', { section_id: sectionId, start_from: startFrom });
        if (!data) break;
        (data.audios || []).forEach((a) => out.audios.push(a));
        (data.playlists || []).forEach((p) => out.playlists.push(p));
        const next = data.section && data.section.next_from;
        if (!next || next === startFrom) break;
        startFrom = next;
      }
      return out;
    },
    async vkPlaylistTracks(pl, modern) {
      const pick = (data) => (Array.isArray(data) ? data : ((data && (data.items || data.audios)) || []));
      if (modern) {
        try {
          const data = await this.vkApi('execute.getPlaylist', { id: pl._plId, owner_id: pl._plOwner, access_key: pl._accessKey || undefined, audio_count: 100, audio_offset: 0, need_playlist: 0, need_owner: 0 });
          const items = pick(data);
          if (items.length) return items;
        } catch (e) { console.warn('vk execute.getPlaylist', e); }
      }
      return pick(await this.vkApi('audio.get', { owner_id: pl._plOwner, album_id: pl._plId, access_key: pl._accessKey || undefined, count: 100, offset: 0 }));
    },
    async syncVk() {
      try {
        const cfg = this.cfg.vk || {};
        const token = this.parseVkToken(cfg.token);
        if (!token) throw new Error('Укажите токен доступа VK');
        const verified = await this.vkVerify();
        const uid = verified.uid;
        const modern = /^vk1\./.test(token);
        const imported = { user: this.state.vk.user, tracks: [], playlists: [] };
        const seen = new Set();
        const addTrack = (raw) => {
          const t = this.mapVkTrack(raw);
          if (t && !seen.has(t.id)) { seen.add(t.id); imported.tracks.push(t); }
          return t;
        };
        const playlists = new Map();
        const addPlaylist = (raw) => {
          const pl = this.mapVkPlaylist(raw);
          if (pl && !playlists.has(pl.id)) playlists.set(pl.id, pl);
          return pl;
        };
        let gotCatalog = false;
        if (modern) {
          try {
            const home = (await this.vkApi('catalog.getAudio', { need_blocks: 1 })) || {};
            gotCatalog = true;
            (home.audios || []).forEach(addTrack);
            (home.playlists || []).forEach(addPlaylist);
            const cat = home.catalog || {};
            const defId = cat.default_section;
            const sections = (Array.isArray(cat.sections) ? cat.sections.slice(0, 8) : []).filter((s) => s && s.id);
            sections.sort((a, b) => (b.id === defId ? 1 : 0) - (a.id === defId ? 1 : 0));
            for (const sec of sections) {
              try {
                const part = await this.vkSection(sec.id, sec.id === defId ? 3 : 1);
                part.audios.forEach(addTrack);
                part.playlists.forEach(addPlaylist);
              } catch (e) { console.warn('vk section', sec.id, e); }
            }
          } catch (e) {
            console.warn('vk catalog', e);
            if (!/CORS|связаться с VK API/i.test(String((e && e.message) || e))) throw e;
          }
        }
        if (!modern || !imported.tracks.length) {
          try {
            const mine = await this.vkApi('audio.get', { owner_id: uid || undefined, count: 100, offset: 0 });
            const items = Array.isArray(mine) ? mine : ((mine && (mine.items || mine.audios)) || []);
            items.forEach(addTrack);
          } catch (e) {
            console.warn('vk audio.get', e);
            if (!gotCatalog) throw e;
          }
        }
        if (!modern) {
          try {
            const pls = await this.vkApi('audio.getPlaylists', { owner_id: uid || undefined, count: 50 });
            const items = Array.isArray(pls) ? pls : ((pls && (pls.items || pls.playlists)) || []);
            items.forEach(addPlaylist);
          } catch (e) { console.warn('vk playlists', e); }
        }
        for (const pl of Array.from(playlists.values()).slice(0, 8)) {
          try {
            const raws = await this.vkPlaylistTracks(pl, modern);
            const ids = [];
            raws.forEach((raw) => { const t = addTrack(raw); if (t) ids.push(t.id); });
            if (ids.length) pl.trackIds = ids;
          } catch (e) { console.warn('vk playlist tracks', pl.id, e); }
        }
        imported.playlists = Array.from(playlists.values()).filter((p) => p.trackIds.length > 0 || !p._count);
        imported.live = true;
        this.setImported('vk', imported);
        this.state.vk.live = true;
        this.state.vk.error = null;
        NP.bus.emit('providers');
        return imported;
      } catch (e) {
        const msg = String((e && e.message) || e);
        this.state.vk.error = msg;
        const badToken = /Токен VK не подошёл|запретил доступ к аудио|Укажите токен/i.test(msg);
        if (badToken && this.cfg.vk && this.cfg.vk.token) {
          // Неверный или просроченный токен не сохраняем: иначе плеер откроется, но музыки не будет.
          const keep = {};
          if (this.cfg.vk.proxy) keep.proxy = this.cfg.vk.proxy;
          this.cfg.vk = keep;
          if (Object.keys(keep).length) S.set('provider.vk', keep); else S.del('provider.vk');
          this.state.vk.connected = false;
          this.state.vk.user = null;
        } else {
          this.state.vk.connected = !!this.parseVkToken((this.cfg.vk || {}).token);
        }
        this.state.vk.live = false;
        NP.bus.emit('providers');
        throw e;
      }
    },
    async resolveVkStream(track) {
      if (!track || track.provider !== 'vk') return null;
      const fresh = track._streamUrl && track._streamAt && !track._vkFailed && Date.now() - track._streamAt < 10 * 60 * 1000;
      if (fresh) { track.src = track._streamUrl; return track._streamUrl; }
      let url = null;
      const cfg = this.cfg.vk || {};
      const token = this.parseVkToken(cfg.token);
      if (token && track.ownerId != null && track.audioId != null) {
        try {
          const data = await this.vkApi('audio.getById', { audios: track.ownerId + '_' + track.audioId });
          const raw = Array.isArray(data) ? data[0] : ((data && (data.items || data.audios)) || [])[0];
          const candidate = raw && (raw.url || raw.fileUrl);
          if (this.vkUsableUrl(candidate)) url = candidate;
        } catch (e) { console.warn('vk refresh url', e); }
      }
      if (!url && !track._vkFailed) url = track._vkUrl || null;
      if (!url) return null;
      track._vkUrl = url;
      track._streamUrl = url; track._streamAt = Date.now(); track._vkFailed = false; track.src = url;
      return url;
    },
    async vkSearch(q) {
      const data = await this.vkApi('audio.search', { q: q, count: 30, offset: 0, sort: 0, autocomplete: 1 });
      const items = Array.isArray(data) ? data : ((data && (data.items || data.audios)) || []);
      return items.map((t) => this.mapVkTrack(t)).filter((t) => t && t.playable);
    },

    async resolveStream(track) {
      if (!track) return null;
      if (track.provider === 'yandex') return this.resolveYandexStream(track);
      if (track.provider === 'vk') return this.resolveVkStream(track);
      return null;
    },
    openExternal(track) {
      if (!track || !track.externalUrl) { NP.toast('Внешняя ссылка недоступна', { type: 'info' }); return; }
      try { window.open(track.externalUrl, '_blank'); } catch (e) { location.href = track.externalUrl; }
    },
    canPlay(track) {
      if (!track) return false;
      /* Пока не подключён ни один сервис, плеер закрыт — локальные файлы тоже не играют. */
      if (!this.hasConnected()) return false;
      if (track.provider === 'local') return !!track.src;
      if (track.provider === 'spotify') return !!track.src;
      if (track.provider === 'yandex') return true;
      /* VK: ссылка на поток временная, поэтому даже без сохранённого src пробуем обновить её через audio.getById. */
      if (track.provider === 'vk') return true;
      return false;
    },

    /* -------------------------------------------------------------- search */
    async search(q, ids) {
      const query = q.trim().toLowerCase();
      const out = { spotify: [], yandex: [], vk: [] };
      const jobs = [];
      const want = ids || ['spotify', 'yandex', 'vk'];
      if (want.includes('spotify') && this.state.spotify.connected && (this.cfg.spotify.accessToken || this.cfg.spotify.token)) jobs.push(this.spotifySearch(q).then((r) => { out.spotify = r; }).catch((e) => { out.spotifyError = e.message; }));
      if (want.includes('yandex') && this.state.yandex.connected && this.cfg.yandex.token) jobs.push(this.yandexSearch(q).then((r) => { out.yandex = r; }).catch((e) => { out.yandexError = e.message; }));
      if (want.includes('vk') && this.state.vk.connected && this.cfg.vk.token) jobs.push(this.vkSearch(q).then((r) => { out.vk = r; }).catch((e) => { out.vkError = e.message; }));
      await Promise.allSettled(jobs);
      return out;
    },
    sync(id) {
      if (id === 'spotify') return this.syncSpotify();
      if (id === 'yandex') return this.syncYandex();
      if (id === 'vk') return this.syncVk();
      return Promise.resolve(null);
    },
    playlists(id) {
      const st = this.state[id];
      return (st && st.imported && st.imported.playlists) || [];
    },
  };

  NP.providers = provider;
})();
