/* Tishora player: queue, shuffle, repeat, likes, playlists, local files, sleep timer */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});
  const U = NP.utils;
  const bus = NP.bus;
  const S = NP.store;

  const DEFAULTS = {
    shuffle: false, repeat: 'off', volume: 0.82, muted: false, speed: 1, crossfade: 0,
    liked: [], userPlaylists: [], history: [],
    eq: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], eqEnabled: true,
    theme: 'aurora', visualizer: 'columns', visualizerV: 2, bgAnim: true, reduceMotion: false,
    sleep: null, queueIds: null, index: 0, context: null,
  };

  /* -------------------------------------------------------------- IndexedDB */
  function openDB() {
    return new Promise((resolve, reject) => {
      if (!window.indexedDB) { reject(new Error('no idb')); return; }
      const req = indexedDB.open('tishora-files', 1);
      req.onupgradeneeded = () => { const db = req.result; if (!db.objectStoreNames.contains('files')) db.createObjectStore('files', { keyPath: 'id' }); };
      req.onsuccess = () => { const db = req.result; migrateLegacyDB(db).then(() => resolve(db), () => resolve(db)); };
      req.onerror = () => reject(req.error);
    });
  }
  /* До 2.0.0 локальные файлы лежали в базе novera-files: один раз переносим их. */
  async function migrateLegacyDB(db) {
    try {
      if (!indexedDB.databases) return;
      const dbs = await indexedDB.databases();
      if (!dbs.some((d) => d && d.name === 'novera-files')) return;
      const old = await new Promise((res, rej) => {
        const r = indexedDB.open('novera-files');
        r.onsuccess = () => res(r.result);
        r.onerror = () => rej(r.error);
      });
      if (old.objectStoreNames.contains('files')) {
        const rows = await new Promise((res, rej) => {
          const q = old.transaction('files', 'readonly').objectStore('files').getAll();
          q.onsuccess = () => res(q.result || []);
          q.onerror = () => rej(q.error);
        });
        if (rows.length) {
          await new Promise((res, rej) => {
            const tx = db.transaction('files', 'readwrite');
            const store = tx.objectStore('files');
            rows.forEach((rec) => { try { store.put(rec); } catch (e) {} });
            tx.oncomplete = res; tx.onerror = () => rej(tx.error);
          });
        }
      }
      old.close();
      try { indexedDB.deleteDatabase('novera-files'); } catch (e) {}
    } catch (e) { /* оставляем старую базу как есть */ }
  }
  async function idbAll() {
    try {
      const db = await openDB();
      return await new Promise((res, rej) => {
        const tx = db.transaction('files', 'readonly');
        const req = tx.objectStore('files').getAll();
        req.onsuccess = () => res(req.result || []);
        req.onerror = () => rej(req.error);
      });
    } catch (e) { return []; }
  }
  async function idbPut(rec) {
    try {
      const db = await openDB();
      await new Promise((res, rej) => {
        const tx = db.transaction('files', 'readwrite');
        tx.objectStore('files').put(rec);
        tx.oncomplete = res; tx.onerror = () => rej(tx.error);
      });
      return true;
    } catch (e) { return false; }
  }
  async function idbDel(id) {
    try {
      const db = await openDB();
      await new Promise((res, rej) => {
        const tx = db.transaction('files', 'readwrite');
        tx.objectStore('files').delete(id);
        tx.oncomplete = res; tx.onerror = () => rej(tx.error);
      });
    } catch (e) {}
  }

  function localCover(title) {
    const h = U.hash(title || 'tishora');
    const h1 = h % 360, h2 = (h1 + 58) % 360;
    const initial = (title || 'N').trim().charAt(0).toUpperCase();
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="hsl(${h1} 75% 46%)"/><stop offset="1" stop-color="hsl(${h2} 70% 24%)"/></linearGradient></defs><rect width="400" height="400" fill="url(#g)"/><circle cx="310" cy="90" r="160" fill="#fff" opacity=".08"/><circle cx="70" cy="340" r="120" fill="#000" opacity=".15"/><g fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="4" stroke-linecap="round"><path d="M160 240v-90l80-14v90"/><circle cx="148" cy="242" r="14"/><circle cx="228" cy="226" r="14"/></g><text x="42" y="360" font-family="Segoe UI, sans-serif" font-size="150" font-weight="700" fill="#fff" opacity=".16">${U.esc(initial)}</text></svg>`;
    return 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  }

  function probeDuration(src) {
    return new Promise((resolve) => {
      const a = new Audio();
      let done = false;
      const fin = (v) => { if (done) return; done = true; a.src = ''; resolve(v); };
      a.preload = 'metadata';
      a.addEventListener('loadedmetadata', () => fin(isFinite(a.duration) ? a.duration : 0));
      a.addEventListener('error', () => fin(0));
      a.src = src;
      setTimeout(() => fin(0), 7000);
    });
  }

  function parseName(name) {
    const clean = name.replace(/\.[a-z0-9]{2,5}$/i, '').replace(/_/g, ' ').trim();
    const m = clean.match(/^(.{2,60}?)\s+[-–—]\s+(.+)$/);
    if (m) return { artist: m[1].trim(), title: m[2].trim() };
    return { artist: 'Локальный файл', title: clean || 'Без названия' };
  }

  /* -------------------------------------------------------------- player */
  const player = {
    state: JSON.parse(JSON.stringify(DEFAULTS)),
    _loadToken: 0,
    _preShuffle: null,
    _fading: false,
    _sleepTimer: null,

    async init() {
      await this.loadLocal();
      const saved = S.get('state', null) || {};
      Object.keys(DEFAULTS).forEach((k) => {
        if (saved[k] !== undefined && k !== 'queueIds') this.state[k] = saved[k];
      });
      /* Визуализаторы переписаны заново: старые режимы (bars/wave/orbit/rings/ribbon)
         и старое «Выкл» из прошлой версии сбрасываем на новый режим по умолчанию. */
      const vizOk = NP.visualizer && NP.visualizer.isMode(saved.visualizer);
      const vizLegacy = saved.visualizerV !== 2;
      if (!vizOk || (vizLegacy && (saved.visualizer === 'off' || saved.visualizer === 'bars' || !saved.visualizer))) {
        this.state.visualizer = (NP.visualizer && NP.visualizer.DEFAULT_MODE) || 'columns';
      }
      /* Демо-каталога больше нет: вычищаем старые ссылки на него из сохранённых данных. */
      const known = (id) => !!(NP.getTrack(id));
      this.state.liked = (Array.isArray(this.state.liked) ? this.state.liked : []).filter(known);
      this.state.history = (Array.isArray(this.state.history) ? this.state.history : []).filter((h) => h && known(h.id));
      this.state.userPlaylists = (Array.isArray(this.state.userPlaylists) ? this.state.userPlaylists : []).map((p) => Object.assign({}, p, { trackIds: (p.trackIds || []).filter(known) }));
      this.state.visualizerV = 2;
      this.state.playing = false;
      this.state.queue = [];
      this.state.index = 0;
      NP.audio.setVolume(this.state.volume);
      NP.audio.setMuted(this.state.muted);
      NP.audio.setSpeed(this.state.speed);
      NP.audio.setEQ(this.state.eq);
      NP.audio.setEQEnabled(this.state.eqEnabled);
      this.bindAudio();
      this.bindMediaSession();

      const ids = Array.isArray(saved.queueIds) ? saved.queueIds : null;
      const queue = ids ? NP.getTracks(ids) : [];
      this.state.context = queue.length ? (saved.context || null) : null;
      this.state.queue = queue;
      this.state.index = U.clamp(saved.index || 0, 0, Math.max(0, queue.length - 1));
      if (queue.length) await this.activate(queue[this.state.index], false);
      this.emit('state');
      this.emit('queue');
      this.emit('liked');
      this.emit('playlists');
      return this;
    },

    /* Плеер доступен только после подключения хотя бы одного сервиса. */
    gated() { return !(NP.providers && NP.providers.hasConnected()); },

    /* Сбросить всё, что связано с проигрыванием (при закрытии плеера). */
    resetPlayback() {
      this._loadToken++;
      this.state.playing = false;
      try { NP.audio.stop(); } catch (e) {}
      this.state.queue = [];
      this.state.index = 0;
      this.state.context = null;
      this._preShuffle = null;
      this.emit('state');
      this.emit('queue');
      this.emit('track', null);
      this.updateMediaState();
      this.persist();
    },

    bindAudio() {
      NP.audio.on('playing', () => { this.state.playing = true; this.emit('state'); this.updateMediaState(); });
      NP.audio.on('paused', () => { this.state.playing = false; this.emit('state'); this.updateMediaState(); });
      NP.audio.on('loaded', (d) => {
        if (d && d.track) {
          const t = NP.getTrack(d.track.id) || d.track;
          if (d.duration) t.duration = d.duration;
          this.emit('track', t);
          this.updateMediaSession(t);
        }
      });
      NP.audio.on('metadata', (d) => {
        if (d && d.track && d.duration) {
          const t = NP.getTrack(d.track.id);
          if (t) t.duration = d.duration;
          this.emit('duration', d.duration);
        }
      });
      NP.audio.on('time', (d) => {
        this.emit('time', d);
        if (d.duration > 0) this.maybeCrossfade(d);
        this.updateMediaPosition(d);
      });
      NP.audio.on('ended', () => this.onEnded());
      NP.audio.on('error', (e) => {
        this.state.playing = false;
        this.emit('state');
        if (e && e.blocked) { NP.toast('Нажмите Play ещё раз', { type: 'info', sub: 'Браузер заблокировал автозапуск' }); return; }
        const tr = e && e.track;
        /* Прямая ссылка Яндекс CDN могла устареть: сбрасываем её, чтобы следующий запуск получил свежую. */
        if (tr && tr.provider === 'yandex' && tr.src) { tr._streamAt = 0; tr._streamUrl = null; tr.src = null; }
        /* У VK ссылка на поток тоже временная: помечаем и в следующий раз попробуем обновить через audio.getById. */
        if (tr && tr.provider === 'vk' && tr.src) { tr._vkFailed = true; tr._streamAt = 0; tr._streamUrl = null; tr.src = null; }
        if (e && e.message) NP.toast('Ошибка воспроизведения', { type: 'error', sub: e.message });
      });
      NP.audio.on('volume', (d) => { this.state.volume = d.volume; this.state.muted = d.muted; this.emit('volume'); this.persist(); });
      NP.audio.on('speed', (d) => { this.state.speed = d.speed; this.emit('speed'); });
    },

    emit(evt, data) { bus.emit('player:' + evt, data); },

    current() { return this.state.queue[this.state.index] || null; },

    async activate(track, autoplay = true) {
      if (!track) return false;
      if (this.gated()) {
        this.state.playing = false;
        this.emit('state');
        return false;
      }
      const token = ++this._loadToken;
      this.state.playing = !!autoplay;
      this.emit('track', track);
      this.updateMediaSession(track);
      if (!NP.providers.canPlay(track)) {
        this.state.playing = false;
        this.emit('state');
        if (track.provider === 'spotify') {
          /* Spotify отдаёт сторонним плеерам только 30-секундные превью, а для части треков — ничего.
             Честно объясняем причину и ведём в Spotify за полной версией. */
          const hasLink = !!track.externalUrl;
          NP.toast('Spotify: полный трек — в приложении', {
            type: 'info',
            sub: hasLink ? 'Spotify не отдаёт превью для этого трека. Полную версию можно открыть в Spotify.' : 'Spotify не отдаёт превью для этого трека.',
            duration: 6500,
            action: hasLink ? { label: 'Открыть в Spotify', onClick: () => NP.providers.openExternal(track) } : undefined,
          });
        } else {
          NP.toast(track.provider === 'yandex' ? 'Поток недоступен в Tishora' : 'Нужен внешний плеер', {
            type: 'info', sub: 'Откройте трек в сервисе — кнопка ниже', action: { label: 'Открыть', onClick: () => NP.providers.openExternal(track) },
          });
        }
        return false;
      }
      const remote = track.provider === 'yandex' || track.provider === 'vk';
      const stale = remote && track._streamAt && Date.now() - track._streamAt > 10 * 60 * 1000;
      if (remote && (!track.src || stale)) {
        if (stale) { track.src = null; track._streamUrl = null; }
        let err = null;
        try { await NP.providers.resolveStream(track); } catch (e) { err = e; console.warn(e); }
        if (!track.src) {
          this.state.playing = false;
          this.emit('state');
          if (autoplay) {
            const titles = { yandex: 'Яндекс не отдал поток', vk: 'VK не отдал поток' };
            NP.toast(titles[track.provider] || 'Сервис не отдал поток', {
              type: 'error',
              sub: (err && err.message) || 'Откройте трек в сервисе',
              duration: 7000,
              action: { label: 'Открыть', onClick: () => NP.providers.openExternal(track) },
            });
          }
          return false;
        }
      }
      try {
        if (token !== this._loadToken) return false;
        await NP.audio.load(track, autoplay);
        this.state.playing = autoplay;
        this.emit('state');
        this.pushHistory(track);
        this.persist();
        this.prefetchNext();
        return true;
      } catch (e) {
        console.warn(e);
        NP.toast('Не удалось загрузить трек', { type: 'error', sub: track.title });
        this.state.playing = false;
        this.emit('state');
        return false;
      }
    },

    /* Заранее готовим поток следующего трека (Яндекс Музыка): пока играет текущий,
       ссылка уже получена, и переключение начинается без ожидания сети. */
    _prefetchTrack(track) {
      if (!track || !track.id) return;
      if (track.provider !== 'yandex') return;
      const fresh = track.src && (!track._streamAt || Date.now() - track._streamAt < 10 * 60 * 1000);
      if (fresh) return;
      const now = Date.now();
      if (track._prefetchingAt && now - track._prefetchingAt < 15000) return;
      track._prefetchingAt = now;
      const P = NP.providers;
      P._silent = (P._silent || 0) + 1;
      const done = () => { P._silent = Math.max(0, (P._silent || 1) - 1); };
      Promise.resolve().then(() => P.resolveStream(track)).then((url) => {
        done();
        if (!url) track._prefetchingAt = 0;
      }).catch(() => { done(); track._prefetchingAt = 0; });
    },
    prefetchNext() {
      const i = this.nextIndex(false);
      if (i < 0) return;
      const next = this.state.queue[i];
      const cur = this.current();
      if (!next || (cur && next.id === cur.id)) return;
      this._prefetchTrack(next);
    },

    pushHistory(track) {
      const h = this.state.history;
      h.unshift({ id: track.id, ts: Date.now() });
      this.state.history = h.slice(0, 120);
      this.emit('history');
    },

    playContext(tracks, startIndex = 0, context = null) {
      if (this.gated()) { this.state.playing = false; this.emit('state'); return; }
      const list = (tracks || []).filter(Boolean);
      if (!list.length) return;
      let index = U.clamp(startIndex, 0, list.length - 1);
      if (this.state.shuffle) {
        const cur = list[index];
        const rest = list.filter((_, i) => i !== index);
        this.state.queue = [cur].concat(U.shuffle(rest));
        this.state.index = 0;
      } else {
        this.state.queue = list.slice();
        this.state.index = index;
      }
      this._preShuffle = null;
      if (context) this.state.context = context;
      this.emit('queue');
      this.activate(this.state.queue[this.state.index], true);
      this.persist();
    },

    playTrack(track, contextList, context) {
      if (!track) return;
      const list = contextList && contextList.length ? contextList : [track];
      const idx = Math.max(0, list.findIndex((t) => t.id === track.id));
      this.playContext(list, idx, context);
    },

    async toggle() {
      if (this.gated()) { this.state.playing = false; this.emit('state'); return; }
      const cur = this.current();
      if (!cur) {
        /* Очереди нет — берём все доступные треки (подключённые сервисы и локальные файлы). */
        const list = NP.allTracks();
        if (list.length) this.playContext(list, 0, { type: 'library', id: 'all', name: 'Библиотека' });
        return;
      }
      if (!NP.providers.canPlay(cur) && !NP.audio.activeDeck().track) { this.activate(cur, true); return; }
      const deck = NP.audio.activeDeck();
      const broken = !!(deck.el && deck.el.error);
      if (deck.track && deck.track.id === cur.id && !broken) NP.audio.toggle();
      else this.activate(cur, true);
    },

    nextIndex(manual) {
      const len = this.state.queue.length;
      if (!len) return -1;
      if (this.state.repeat === 'one' && !manual) return this.state.index;
      let i = this.state.index + 1;
      if (i >= len) {
        if (this.state.repeat === 'all' || manual) i = 0;
        else return -1;
      }
      return i;
    },

    async next(manual = true) {
      if (this.gated()) { this.state.playing = false; this.emit('state'); return; }
      const i = this.nextIndex(manual);
      if (i < 0) { this.stopEnd(); return; }
      if (i === this.state.index && this.state.repeat === 'one' && !manual) { NP.audio.seek(0); NP.audio.play(); return; }
      this.state.index = i;
      this.emit('queue');
      await this.activate(this.state.queue[i], true);
      this.persist();
    },

    async prev() {
      if (this.gated()) { this.state.playing = false; this.emit('state'); return; }
      if (NP.audio.getTime() > 4) { NP.audio.seek(0); return; }
      const len = this.state.queue.length;
      if (!len) return;
      this.state.index = (this.state.index - 1 + len) % len;
      this.emit('queue');
      await this.activate(this.state.queue[this.state.index], true);
      this.persist();
    },

    seek(t) {
      if (this.gated()) return;
      NP.audio.seek(t); this.emit('time', { time: NP.audio.getTime(), duration: NP.audio.getDuration() });
    },

    stopEnd() {
      this.state.playing = false;
      NP.audio.pause();
      this.emit('state');
      if (this.state.sleep && this.state.sleep.mode === 'end') this.endSleep();
    },

    onEnded() {
      if (this.gated()) { this.state.playing = false; this.emit('state'); return; }
      if (this.state.sleep && this.state.sleep.mode === 'end') { this.endSleep(); return; }
      if (this.state.repeat === 'one') { NP.audio.seek(0); NP.audio.play(); return; }
      const i = this.nextIndex(false);
      if (i < 0) { this.stopEnd(); return; }
      this.state.index = i;
      this.emit('queue');
      this.activate(this.state.queue[i], true);
      this.persist();
    },

    maybeCrossfade(d) {
      if (this.gated()) return;
      if (!this.state.crossfade || this.state.crossfade < 1) return;
      if (this._fading || this.state.repeat === 'one') return;
      if (!d || !d.duration) return;
      if (d.duration < this.state.crossfade + 8) return;
      if (d.duration - d.time > this.state.crossfade) return;
      const i = this.nextIndex(false);
      if (i < 0) return;
      this._fading = true;
      const track = this.state.queue[i];
      NP.audio.crossfadeTo(track, this.state.crossfade).then((ok) => {
        this._fading = false;
        if (!ok) return;
        this.state.index = i;
        this.state.playing = true;
        this.emit('queue');
        this.emit('track', track);
        this.pushHistory(track);
        this.updateMediaSession(track);
        this.persist();
      }).catch(() => { this._fading = false; });
    },

    toggleShuffle() {
      this.state.shuffle = !this.state.shuffle;
      if (this.state.shuffle) {
        const cur = this.current();
        this._preShuffle = { queue: this.state.queue.slice(), index: this.state.index };
        const rest = this.state.queue.filter((_, i) => i !== this.state.index);
        this.state.queue = cur ? [cur].concat(U.shuffle(rest)) : U.shuffle(this.state.queue);
        this.state.index = 0;
        NP.toast('Перемешивание включено', { type: 'info', icon: 'shuffle' });
      } else {
        if (this._preShuffle) {
          const curId = this.current() && this.current().id;
          this.state.queue = this._preShuffle.queue;
          const idx = this.state.queue.findIndex((t) => t.id === curId);
          this.state.index = idx >= 0 ? idx : 0;
          this._preShuffle = null;
        }
        NP.toast('Перемешивание выключено', { type: 'info' });
      }
      this.emit('shuffle');
      this.emit('queue');
      this.persist();
    },

    cycleRepeat() {
      const order = ['off', 'all', 'one'];
      this.state.repeat = order[(order.indexOf(this.state.repeat) + 1) % 3];
      const labels = { off: 'Повтор выключен', all: 'Повтор очереди', one: 'Повтор трека' };
      NP.toast(labels[this.state.repeat], { type: 'info' });
      this.emit('repeat');
      this.persist();
    },

    toggleLike(id) {
      const trackId = id || (this.current() && this.current().id);
      if (!trackId) return;
      const i = this.state.liked.indexOf(trackId);
      if (i >= 0) { this.state.liked.splice(i, 1); NP.toast('Удалено из «Мне нравится»', { type: 'info' }); }
      else { this.state.liked.unshift(trackId); NP.toast('Добавлено в «Мне нравится»', { type: 'success', icon: 'heart' }); }
      this.emit('liked');
      this.emit('state');
      this.persist();
    },

    isLiked(id) { return this.state.liked.indexOf(id) >= 0; },

    addToQueue(track) {
      if (!track) return;
      this.state.queue.push(track);
      this.emit('queue');
      this.persist();
      NP.toast('Добавлено в очередь', { type: 'success', sub: track.title });
    },

    playNext(track) {
      if (!track) return;
      this.state.queue.splice(this.state.index + 1, 0, track);
      this.emit('queue');
      this.persist();
      NP.toast('Следующим заиграет', { type: 'success', sub: track.title });
    },

    removeFromQueue(index) {
      if (index < 0 || index >= this.state.queue.length) return;
      const wasCurrent = index === this.state.index;
      this.state.queue.splice(index, 1);
      if (wasCurrent) {
        if (!this.state.queue.length) { this.state.index = 0; NP.audio.stop(); }
        else { this.state.index = Math.min(this.state.index, this.state.queue.length - 1); this.activate(this.state.queue[this.state.index], this.state.playing); }
      } else if (index < this.state.index) this.state.index--;
      this.emit('queue');
      this.persist();
    },

    reorderQueue(from, to) {
      if (from === to || from < 0 || to < 0) return;
      const cur = this.current();
      const q = this.state.queue.slice();
      const [moved] = q.splice(from, 1);
      q.splice(to, 0, moved);
      this.state.queue = q;
      this.state.index = Math.max(0, q.findIndex((t) => cur && t.id === cur.id));
      this.emit('queue');
      this.persist();
    },

    clearUpcoming() {
      const cur = this.current();
      this.state.queue = cur ? [cur] : [];
      this.state.index = 0;
      this.emit('queue');
      this.persist();
      NP.toast('Очередь очищена', { type: 'info' });
    },

    /* ---------------------------------------------------------- playlists */
    createPlaylist(title, description = '') {
      const pl = {
        id: 'pl-' + U.uid('u'), title: title || 'Новый плейлист', description,
        trackIds: [], colors: ['#3ef0c2', '#8b5cf6'], createdAt: Date.now(), updatedAt: Date.now(), custom: true,
      };
      this.state.userPlaylists.unshift(pl);
      this.emit('playlists');
      this.persist();
      return pl;
    },
    deletePlaylist(id) {
      this.state.userPlaylists = this.state.userPlaylists.filter((p) => p.id !== id);
      this.emit('playlists');
      this.persist();
    },
    renamePlaylist(id, title, description) {
      const pl = this.state.userPlaylists.find((p) => p.id === id);
      if (!pl) return;
      if (title != null) pl.title = title;
      if (description != null) pl.description = description;
      pl.updatedAt = Date.now();
      this.emit('playlists');
      this.persist();
    },
    addToPlaylist(plId, trackId) {
      const pl = this.state.userPlaylists.find((p) => p.id === plId);
      if (!pl || !trackId) return;
      if (pl.trackIds.includes(trackId)) { NP.toast('Трек уже в плейлисте', { type: 'info' }); return; }
      pl.trackIds.push(trackId);
      pl.updatedAt = Date.now();
      this.emit('playlists');
      this.persist();
      NP.toast('Добавлено в «' + pl.title + '»', { type: 'success' });
    },
    removeFromPlaylist(plId, trackId) {
      const pl = this.state.userPlaylists.find((p) => p.id === plId);
      if (!pl) return;
      pl.trackIds = pl.trackIds.filter((id) => id !== trackId);
      pl.updatedAt = Date.now();
      this.emit('playlists');
      this.persist();
    },
    reorderPlaylist(plId, from, to) {
      const pl = this.state.userPlaylists.find((p) => p.id === plId);
      if (!pl) return;
      const ids = pl.trackIds.slice();
      const [m] = ids.splice(from, 1);
      ids.splice(to, 0, m);
      pl.trackIds = ids;
      pl.updatedAt = Date.now();
      this.emit('playlists');
      this.persist();
    },

    /* ---------------------------------------------------------- local files */
    async loadLocal() {
      NP.localTracks = [];
      const rows = await idbAll();
      rows.forEach((row) => {
        if (!row.blob) return;
        const track = {
          id: row.id, provider: 'local', title: row.title, artist: row.artist,
          album: row.album || 'Локальные файлы', genre: 'Локально', year: row.year || null,
          duration: row.duration || 0, src: URL.createObjectURL(row.blob),
          cover: row.cover || localCover(row.title), colors: row.colors || ['#38bdf8', '#8b5cf6'],
          addedAt: row.addedAt || Date.now(), playable: true,
        };
        NP.localTracks.push(track);
      });
      return NP.localTracks;
    },

    async importFiles(fileList) {
      const files = Array.from(fileList || []).filter((f) => (f.type && f.type.startsWith('audio/')) || /\.(mp3|wav|ogg|flac|m4a|aac|opus|wma)$/i.test(f.name));
      if (!files.length) { NP.toast('Аудиофайлы не найдены', { type: 'error' }); return []; }
      NP.toast('Импорт ' + files.length + ' файл(ов)…', { type: 'info', duration: 1600 });
      const added = [];
      for (const f of files) {
        try {
          const parsed = parseName(f.name);
          const id = 'local:' + U.uid('f');
          const src = URL.createObjectURL(f);
          const duration = await probeDuration(src);
          const track = {
            id, provider: 'local', title: parsed.title, artist: parsed.artist,
            album: 'Локальные файлы', genre: 'Локально', duration, src,
            cover: localCover(parsed.title), colors: ['#38bdf8', '#8b5cf6'], addedAt: Date.now(), playable: true,
          };
          NP.localTracks.push(track);
          added.push(track);
          await idbPut({ id, title: track.title, artist: track.artist, album: track.album, duration, cover: track.cover, colors: track.colors, addedAt: track.addedAt, blob: f });
        } catch (e) { console.warn('import', f.name, e); }
      }
      this.emit('local');
      NP.bus.emit('library:changed');
      if (added.length) {
        NP.toast('Добавлено: ' + added.length, { type: 'success', sub: 'Локальные файлы в библиотеке' });
        if (!this.gated()) this.playContext(added, 0, { type: 'local', id: 'local', name: 'Локальные файлы' });
      }
      return added;
    },

    async removeLocalTrack(id) {
      const t = (NP.localTracks || []).find((x) => x.id === id);
      if (t) { try { URL.revokeObjectURL(t.src); } catch (e) {} }
      NP.localTracks = (NP.localTracks || []).filter((x) => x.id !== id);
      await idbDel(id);
      this.state.liked = this.state.liked.filter((x) => x !== id);
      this.state.history = this.state.history.filter((h) => h.id !== id);
      this.state.queue = this.state.queue.filter((x) => x.id !== id);
      if (this.state.index >= this.state.queue.length) this.state.index = Math.max(0, this.state.queue.length - 1);
      this.emit('local'); this.emit('queue'); this.emit('liked');
      this.persist();
      NP.toast('Файл удалён', { type: 'info' });
    },

    /* ---------------------------------------------------------- sleep */
    setSleep(minutes) {
      clearTimeout(this._sleepTimer);
      if (!minutes) {
        this.state.sleep = null;
        this.emit('sleep');
        NP.toast('Таймер сна выключен', { type: 'info' });
        this.persist();
        return;
      }
      if (minutes === 'end') {
        this.state.sleep = { mode: 'end' };
        NP.toast('Сон после текущего трека', { type: 'info', icon: 'moon' });
        this.emit('sleep'); this.persist();
        return;
      }
      const until = Date.now() + minutes * 60000;
      this.state.sleep = { mode: 'minutes', until, minutes };
      this._sleepTimer = setTimeout(() => this.sleepFade(), minutes * 60000);
      this.emit('sleep');
      NP.toast('Таймер сна: ' + minutes + ' мин', { type: 'info', icon: 'moon' });
      this.persist();
    },

    sleepFade() {
      const startVol = this.state.volume;
      let step = 0;
      const iv = setInterval(() => {
        step++;
        NP.audio.setVolume(startVol * Math.max(0, 1 - step / 20));
        if (step >= 20) {
          clearInterval(iv);
          NP.audio.pause();
          NP.audio.setVolume(startVol);
          this.endSleep();
        }
      }, 120);
    },

    endSleep() {
      clearTimeout(this._sleepTimer);
      this.state.sleep = null;
      this.emit('sleep');
      this.persist();
      NP.toast('Таймер сна завершён', { type: 'info', icon: 'moon' });
    },

    sleepRemaining() {
      const s = this.state.sleep;
      if (!s) return 0;
      if (s.mode === 'minutes') return Math.max(0, s.until - Date.now());
      return 0;
    },

    /* ---------------------------------------------------------- misc */
    setVolume(v) {
      this.state.volume = U.clamp(v, 0, 1);
      this.state.muted = false;
      NP.audio.setVolume(this.state.volume);
      NP.audio.setMuted(false);
      this.emit('volume');
      this.persist();
    },
    toggleMute() {
      NP.audio.setMuted(!this.state.muted);
    },
    setSpeed(v) {
      this.state.speed = v;
      NP.audio.setSpeed(v);
      this.emit('speed');
      this.persist();
    },
    setCrossfade(sec) {
      this.state.crossfade = sec;
      this.emit('settings');
      this.persist();
    },
    setEQ(bands) { this.state.eq = bands.slice(); NP.audio.setEQ(bands); this.emit('eq'); this.persist(); },
    setEQEnabled(on) { this.state.eqEnabled = !!on; NP.audio.setEQEnabled(on); this.emit('eq'); this.persist(); },
    setTheme(id) { this.state.theme = id; this.emit('theme'); this.persist(); },
    setVisualizer(v) { this.state.visualizer = v; this.emit('visualizer'); this.persist(); },
    setBgAnim(v) { this.state.bgAnim = !!v; this.emit('settings'); this.persist(); },
    setReduceMotion(v) { this.state.reduceMotion = !!v; this.emit('settings'); this.persist(); },

    persist() {
      if (this._persistTimer) clearTimeout(this._persistTimer);
      this._persistTimer = setTimeout(() => {
        const st = this.state;
        S.set('state', {
          shuffle: st.shuffle, repeat: st.repeat, volume: st.volume, muted: st.muted, speed: st.speed,
          crossfade: st.crossfade, liked: st.liked, userPlaylists: st.userPlaylists, history: st.history.slice(0, 60),
          eq: st.eq, eqEnabled: st.eqEnabled, theme: st.theme, visualizer: st.visualizer, visualizerV: 2,
          bgAnim: st.bgAnim, reduceMotion: st.reduceMotion, queueIds: st.queue.map((t) => t.id),
          index: st.index, context: st.context,
        });
      }, 200);
    },

    bindMediaSession() {
      if (!('mediaSession' in navigator)) return;
      const ms = navigator.mediaSession;
      const safe = (action, fn) => { try { ms.setActionHandler(action, fn); } catch (e) {} };
      safe('play', () => this.toggle());
      safe('pause', () => this.toggle());
      safe('previoustrack', () => this.prev());
      safe('nexttrack', () => this.next(true));
      safe('seekbackward', (d) => this.seek(Math.max(0, NP.audio.getTime() - (d.seekOffset || 10))));
      safe('seekforward', (d) => this.seek(NP.audio.getTime() + (d.seekOffset || 10)));
      safe('seekto', (d) => this.seek(d.seekTime || 0));
    },
    updateMediaSession(track) {
      if (!('mediaSession' in navigator) || !window.MediaMetadata) return;
      if (!track) { try { navigator.mediaSession.metadata = null; } catch (e) {} return; }
      try {
        navigator.mediaSession.metadata = new MediaMetadata({
          title: track.title, artist: track.artist, album: track.album || 'Tishora',
          artwork: [{ src: track.cover, sizes: '512x512', type: track.cover.endsWith('.svg') ? 'image/svg+xml' : 'image/jpeg' }],
        });
      } catch (e) {}
    },
    updateMediaState() {
      if (!('mediaSession' in navigator)) return;
      try { navigator.mediaSession.playbackState = this.state.playing ? 'playing' : 'paused'; } catch (e) {}
    },
    updateMediaPosition(d) {
      if (!('mediaSession' in navigator) || !navigator.mediaSession.setPositionState) return;
      try {
        if (d && d.duration && isFinite(d.duration)) navigator.mediaSession.setPositionState({ duration: d.duration, playbackRate: this.state.speed, position: Math.min(d.time, d.duration) });
      } catch (e) {}
    },
  };

  NP.player = player;
})();
