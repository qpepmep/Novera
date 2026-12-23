/* Tishora UI core: routing, shell, player bar, now playing, drawer, theme */
(function () {
  'use strict';
  const NP = window.NP;
  const U = NP.utils, $ = U.$, $$ = U.$$, esc = U.esc, icon = NP.icon;

  const SPEEDS = [0.75, 1, 1.25, 1.5, 1.75, 2];
  const EQ_LABELS = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];
  const EQ_NAMES = { flat: 'Ровно', bass: 'Бас', electronic: 'Электро', vocal: 'Вокал', rock: 'Рок', lofi: 'Lo-Fi', jazz: 'Джаз', classical: 'Классика', night: 'Ночь' };
  function plural(n, one, few, many) {
    const a = Math.abs(n) % 100, b = a % 10;
    if (a > 10 && a < 20) return many;
    if (b > 1 && b < 5) return few;
    if (b === 1) return one;
    return many;
  }
  function tracksWord(n) { return n + ' ' + plural(n, 'трек', 'трека', 'треков'); }
  function durationText(sec) {
    const m = Math.round((sec || 0) / 60);
    if (m < 60) return m + ' мин';
    return Math.floor(m / 60) + ' ч ' + (m % 60) + ' мин';
  }
  function providerShort(id) { return (NP.PROVIDERS_META[id] || {}).short || id; }
  function providerChip(t) {
    if (!t || !t.provider) return '';
    return `<span class="src-chip src-${esc(t.provider)}"><i></i>${esc(providerShort(t.provider))}</span>`;
  }
  function mosaic(tracks, colors, cls) {
    const c1 = (colors && colors[0]) || '#3ef0c2', c2 = (colors && colors[1]) || '#8b5cf6';
    const arts = (tracks || []).slice(0, 4).map((t) => t && t.cover).filter(Boolean);
    let inner;
    if (!arts.length) inner = `<span class="mosaic-empty">${icon('music')}</span>`;
    else if (arts.length === 1) inner = `<img src="${esc(arts[0])}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'">`;
    else inner = arts.slice(0, 4).map((a) => `<img src="${esc(a)}" alt="" loading="lazy" onerror="this.onerror=null;this.remove()">`).join('');
    return `<div class="mosaic ${arts.length <= 1 ? 'single' : ''} ${cls || ''}" style="--m-c1:${c1};--m-c2:${c2}">${inner}</div>`;
  }
  function emptyState(iconName, title, text, btn) {
    return `<div class="empty"><div class="empty-ico">${icon(iconName)}</div><h3>${esc(title)}</h3><p>${esc(text)}</p>${btn || ''}</div>`;
  }
  function sectionHead(title, sub, more) {
    return `<div class="section-head"><div><h2>${title}</h2>${sub ? `<p>${sub}</p>` : ''}</div>${more || ''}</div>`;
  }
  function randomInt(n) { return Math.floor(Math.random() * Math.max(1, n)); }

  const ui = (NP.ui = {
    route: { name: 'home', parts: [], params: {} },
    actions: {},
    lists: {},
    sliders: {},
    drawerTab: 'queue',
    libTab: 'playlists',
    searchQuery: '',
    searchState: null,
    _searchSeq: 0,
    _searchTimer: null,
    _stack: [],
    _idx: 0,
    _seeking: false,
    _npLyricIdx: -2,
    _npLyricTrack: null,
    _lyrTrack: null,
    _lyrIdx: -2,
    npViz: null,
    nowPlayingOpen: false,
    booted: false,
    localShell: false,
    gated: null,

    plural, tracksWord, durationText, providerShort, providerChip, mosaic, emptyState, sectionHead, randomInt,
    action(name, fn) { this.actions[name] = fn; },

    /* ================================================================ GATE */
    /* Плеер закрыт, пока не подключён хотя бы один реальный сервис. */
    syncLocalShell() {
      const on = !!(NP.providers && NP.providers.localShell);
      this.localShell = on;
      const root = document.documentElement;
      const hadNative = root.classList.contains('shell-native');
      const native = !!(on && window.pywebview && window.pywebview.api && typeof window.pywebview.api.window_cmd === 'function');
      root.classList.toggle('shell-local', on);
      root.classList.toggle('shell-web', !on);
      root.classList.toggle('shell-native', native);
      if (on && NP.updater && NP.updater.ensureStart) { try { NP.updater.ensureStart(); } catch (e) {} }
      /* pywebview подключает JS API после загрузки страницы: если локальная оболочка
         определилась раньше, перерисовываем карточки — VK показывает кнопку входа в приложении. */
      if (native && !hadNative && this.booted) {
        const r = this.route && this.route.name;
        if (r === 'integrations' || r === 'versions' || r === 'home') this.renderView();
        if (this._gateModal && this._gateModal.wrap && this._gateModal.wrap.isConnected && this._gateModalId) this.openProviderSetup(this._gateModalId);
      }
    },
    syncGate(force) {
      const providers = NP.providers;
      const allowed = !!(providers && providers.hasConnected());
      const entered = !this.gated || !!force;   // первый проход или вернулись к заглушке
      this.gated = !allowed;
      const gate = $('#gate');
      const app = $('#app');
      if (gate) gate.hidden = allowed;
      if (app) app.classList.toggle('is-gated', !allowed);
      document.documentElement.classList.toggle('gated', !allowed);
      if (allowed && this._gateModal) { try { this._gateModal.close(); } catch (e) {} this._gateModal = null; this._gateModalId = null; }
      if (allowed && NP.player && !NP.player.current()) {
        const ta = $('#pb-artist');
        if (ta && ta.textContent === 'Подключите сервис') ta.textContent = 'Выберите трек';
      }
      if (!allowed) {
        this.closeNowPlaying();
        this.closeDrawer();
        this.closeMenu();
        if (entered) {
          if (NP.player) { try { NP.player.resetPlayback(); } catch (e) { console.warn('[gate] reset', e); } }
          if ($('#toasts')) $('#toasts').innerHTML = '';
          this.closeGlobalModal();
          if (NP.ui && NP.ui.closePalette) NP.ui.closePalette();
        }
      }
      this.renderGate();
      if (NP.player) this.syncAll();
      this.syncKeyHints();
      return allowed;
    },
    /* Обновляет список подключённых сервисов на экране-заглушке без перерисовки всей формы. */
    renderGate() {
      const list = $('#gate-list');
      if (!list) return;
      const ids = ['yandex', 'vk', 'spotify'];
      const connected = NP.providers.connectedIds();
      list.innerHTML = ids.map((id) => {
        const m = NP.PROVIDERS_META[id];
        const on = connected.indexOf(id) >= 0;
        return `<button class="gate-card ${on ? 'on' : ''}" data-gate="${id}" type="button" style="--pc:${m.color};--pbg:${m.bg}">
          <span class="gate-card-logo"><img src="assets/logo-${id}.svg?v=5" alt=""></span>
          <span class="gate-card-main"><b>${esc(m.name)}</b><small>${on ? 'Подключён' : esc(m.tag)}</small></span>
          <span class="gate-card-go">${on ? icon('check') : icon('chevron-right')}</span>
        </button>`;
      }).join('');
      const sub = $('#gate-sub');
      if (sub) sub.textContent = connected.length ? 'Можно подключать ещё сервисы — плеер уже открыт.' : 'Подключите любой сервис — после этого плеер откроется.';
      const count = $('#gate-count');
      if (count) count.textContent = connected.length ? connected.length + ' из ' + ids.length : '0 из ' + ids.length;
    },
    /* Настройка сервиса поверх заглушки: форма та же, что в карточке на странице «Сервисы». */
    openProviderSetup(id) {
      if (!NP.PROVIDERS_META[id]) return;
      this.closeGlobalModal();
      this._gateModalId = id;
      const body = `<div class="gate-setup">${this.providerCard(id)}</div>`;
      this._gateModal = NP.modal({
        eyebrow: 'Подключение', title: NP.PROVIDERS_META[id].name, size: 'sm', className: 'gate-setup-modal', body,
        onMount: (wrap, close) => {
          wrap.addEventListener('click', (e) => {
            if (e.target.closest('[data-action="provider-steps"]')) { setTimeout(close, 30); return; }
            if (e.target.closest('[data-action="connect-provider"], [data-action="connect-yandex-token"], [data-action="yandex-login"], [data-action="vk-login"], [data-action="spotify-login"]')) {
              /* Вход через VK, Spotify и код Яндекса завершаются не сразу: закрываем окно,
                 как только сервис подключён и заглушка открыла плеер. */
              const timer = setInterval(() => {
                if (!wrap.isConnected) { clearInterval(timer); return; }
                const st = NP.providers.state[id] || {};
                if (st.connected && !NP.ui.gated) { clearInterval(timer); close(); }
              }, 300);
              setTimeout(() => clearInterval(timer), 15 * 60 * 1000);
            }
          });
        },
      });
    },
    closeGlobalModal() {
      if (NP.closeAllModals) NP.closeAllModals();
    },
    /* Закрывает всё, что не должно быть доступно при заглушке. */
    guardGate() {
      if (this.gated) { this.syncGate(); return true; }
      return false;
    },
    syncKeyHints() {
      const app = $('#app');
      if (app) app.classList.toggle('is-gated', !!this.gated);
    },

    /* ================================================================ INIT */
    init() {
      NP.hydrateIcons(document);
      this.npViz = new NP.visualizer.Visualizer($('#np-viz'));
      this.buildSliders();
      this.bindBus();
      this.bindGlobal();
      this.applyTheme(NP.player.state.theme);
      this.applyAppearance();
      this.syncLocalShell();
      this.renderSidebar();
      this.updateHistoryButtons();
      this.syncAll();
      this.syncGate(true);
      const h = this.toHash(location.hash || '#/home');
      this._stack = [h];
      this._idx = 0;
      if (!location.hash) { try { history.replaceState(null, '', h); } catch (e) {} }
      this.route = this.parseHash(h);
      this.renderView();
      window.addEventListener('hashchange', () => this.onHashChange());
      window.addEventListener('pywebviewready', () => this.syncLocalShell());
      this.booted = true;
    },

    bootDone() {
      const app = $('#app'), boot = $('#boot');
      if (boot) { boot.classList.add('hide'); setTimeout(() => boot.remove(), 700); }
      if (app) app.classList.remove('booting');
    },

    /* ============================================================= ROUTING */
    toHash(h) {
      h = String(h || '').trim();
      if (!h || h === '#' || h === '#/') return '#/home';
      if (h.charAt(0) !== '#') h = '#' + (h.charAt(0) === '/' ? '' : '/') + h;
      if (h.charAt(1) !== '/') h = '#/' + h.slice(1);
      return h;
    },
    parseHash(h) {
      h = this.toHash(h || location.hash);
      const raw = h.slice(2);
      const qi = raw.indexOf('?');
      const pathPart = qi >= 0 ? raw.slice(0, qi) : raw;
      const queryPart = qi >= 0 ? raw.slice(qi + 1) : '';
      const parts = pathPart.split('/').filter(Boolean).map((p) => { try { return decodeURIComponent(p); } catch (e) { return p; } });
      return { name: parts[0] || 'home', parts, params: { id: parts[1] || '', sub: parts[2] || '' }, query: queryPart };
    },
    nav(h) {
      const target = this.toHash(h);
      if (this.toHash(location.hash || '#/home') === target) { this.renderView(); return; }
      location.hash = target;
    },
    onHashChange() {
      const h = this.toHash(location.hash || '#/home');
      if (this._stack[this._idx] === h) { this.renderRoute(); return; }
      if (this._idx > 0 && this._stack[this._idx - 1] === h) { this._idx--; this.renderRoute(); return; }
      if (this._idx < this._stack.length - 1 && this._stack[this._idx + 1] === h) { this._idx++; this.renderRoute(); return; }
      this._stack = this._stack.slice(0, this._idx + 1);
      this._stack.push(h);
      this._idx = this._stack.length - 1;
      this.renderRoute();
    },
    back() {
      if (this._idx > 0) { this._idx--; const h = this._stack[this._idx]; if (this.toHash(location.hash) === h) this.renderRoute(); else location.hash = h; }
      this.updateHistoryButtons();
    },
    forward() {
      if (this._idx < this._stack.length - 1) { this._idx++; const h = this._stack[this._idx]; if (this.toHash(location.hash) === h) this.renderRoute(); else location.hash = h; }
      this.updateHistoryButtons();
    },
    updateHistoryButtons() {
      const b = $('#btn-back'), f = $('#btn-forward');
      if (b) b.disabled = this._idx <= 0;
      if (f) f.disabled = this._idx >= this._stack.length - 1;
    },
    renderRoute() {
      this.closeMenu();
      this.closeSidebar();
      this.route = this.parseHash(location.hash);
      if (this.route.name === 'search') {
        let q = '';
        const m = /(?:^|&)q=([^&]*)/.exec(this.route.query || '');
        if (m) { try { q = decodeURIComponent(m[1].replace(/\+/g, ' ')); } catch (e) { q = m[1]; } }
        else if (this.route.parts[1]) { q = this.route.parts.slice(1).join('/'); }
        if (q) {
          this.searchQuery = q;
          const top = $('#top-search-input'); if (top) top.value = q;
          if (this.route.query) {
            try { history.replaceState(null, '', '#/search'); this._stack[this._idx] = '#/search'; } catch (e) {}
          }
        }
      }
      this.updateHistoryButtons();
      this.updateNav();
      const view = $('#view');
      if (view) view.scrollTop = 0;
      this.renderView();
      if (this.route.name === 'search') this.startSearch((this.searchQuery || '').trim());
    },
    renderView() {
      const view = $('#view');
      if (!view) return;
      this.lists = {};
      view.className = 'view view-' + this.route.name;
      view.innerHTML = this.routeHTML();
      this.afterRender();
      this.updateNav();
      this.refreshCurrentRows();
    },
    routeHTML() {
      const r = this.route;
      switch (r.name) {
        case 'home': return this.viewHome();
        case 'search': return this.viewSearch();
        case 'library': return this.viewLibrary();
        case 'liked': return this.viewLiked();
        case 'local': return this.viewLocal();
        case 'recent': return this.viewRecent();
        case 'playlist': return this.viewPlaylist(r.params.id);
        case 'album': return this.viewAlbum(r.params.id);
        case 'artist': return this.viewArtist(r.params.id);
        case 'genre': return this.viewGenre(r.params.id);
        case 'integrations': return this.viewIntegrations();
        case 'versions': return this.viewVersions();
        default: return this.viewNotFound();
      }
    },
    afterRender() {
      const view = $('#view');
      if (!view) return;
      $$('.reveal', view).forEach((el, i) => { el.style.animationDelay = Math.min(i * 32, 420) + 'ms'; });
      this.updateDocTitle();
      if (NP.updater && NP.updater.syncAll) { try { NP.updater.syncAll(); } catch (e) {} }
    },
    updateNav() {
      const r = this.route;
      $$('.nav-item, .side-link').forEach((a) => {
        let active = false;
        if (a.dataset.nav) active = a.dataset.nav === r.name;
        else if (a.dataset.navKey === 'integrations') active = r.name === 'integrations';
        else if (a.dataset.navKey === 'playlist') active = r.name === 'playlist' && a.dataset.navId === r.params.id;
        a.classList.toggle('active', active);
      });
    },
    updateDocTitle() {
      const t = NP.player && NP.player.current();
      const gate = this.gated && (!NP.providers || !NP.providers.hasConnected());
      if (!t || gate) { document.title = 'Tishora'; return; }
      const playing = NP.player.state.playing;
      document.title = (playing ? '▶ ' : '') + t.title + ' — ' + t.artist + ' · Tishora';
    },

    /* ============================================================= SIDEBAR */
    findPlaylist(id) {
      const user = (NP.player.state.userPlaylists || []).find((p) => p.id === id);
      if (user) return user;
      for (const pid of ['spotify', 'yandex', 'vk']) {
        const st = NP.providers.state[pid];
        const pls = (st && st.imported && st.imported.playlists) || [];
        const hit = pls.find((p) => p.id === id);
        if (hit) return hit;
      }
      return null;
    },
    renderSidebar() {
      const wrap = $('#side-playlists');
      const st = NP.player.state;
      if (wrap) {
        const items = [];
        (st.userPlaylists || []).forEach((p) => {
          items.push(`<a class="side-link" href="#/playlist/${encodeURIComponent(p.id)}" data-nav-key="playlist" data-nav-id="${esc(p.id)}"><span class="side-link-ico custom">${icon('list-music')}</span><span class="side-link-text">${esc(p.title)}</span></a>`);
        });
        ['yandex', 'vk', 'spotify'].forEach((pid) => {
          (NP.providers.playlists(pid) || []).forEach((p) => {
            items.push(`<a class="side-link" href="#/playlist/${encodeURIComponent(p.id)}" data-nav-key="playlist" data-nav-id="${esc(p.id)}"><span class="side-link-ico src-${pid}">${icon('cloud')}</span><span class="side-link-text">${esc(p.title)}</span></a>`);
          });
        });
        if (!items.length) items.push(`<span class="side-empty">${NP.providers.hasConnected() ? 'Плейлистов пока нет' : 'Появятся после подключения'}</span>`);
        wrap.innerHTML = items.join('');
      }
      const svc = $('#side-services');
      if (svc) {
        svc.innerHTML = ['spotify', 'yandex', 'vk'].map((id) => {
          const s = NP.providers.status(id), m = NP.PROVIDERS_META[id];
          return `<a class="side-link" href="#/integrations" data-nav-key="integrations"><span class="side-link-ico src-${id}" style="--c:${m.color}">${icon('plug')}</span><span class="side-link-text">${esc(m.short)}</span><span class="svc-dot ${s.connected ? 'on' : ''}" title="${esc(s.label)}"></span></a>`;
        }).join('');
      }
      const lc = $('#nav-liked-count');
      if (lc) lc.textContent = (st.liked && st.liked.length) ? String(st.liked.length) : '';
      const badges = $$('[data-shell-version]');
      badges.forEach((b) => { b.textContent = NP.APP_VERSION; });
      this.updateNav();
    },

    /* ============================================================ TRACK ROWS */
    reg(key, tracks, context) {
      this.lists[key] = { tracks: tracks || [], context: context || null };
      return key;
    },
    trackList(tracks, opts) {
      opts = opts || {};
      if (!tracks || !tracks.length) return '';
      const key = opts.key || U.uid('list');
      this.reg(key, tracks, opts.context || { type: 'list', id: key, name: opts.name || 'Список' });
      return this.trackListHTML(key, tracks, opts);
    },
    trackListHTML(key, tracks, opts) {
      opts = opts || {};
      return `<div class="track-list ${opts.cls || ''}" data-list-key="${esc(key)}" role="list">${tracks.map((t, i) => this.trackRow(t, i, opts)).join('')}</div>`;
    },
    trackRow(t, i, opts) {
      opts = opts || {};
      const liked = NP.player.isLiked(t.id);
      const cur = NP.player.current();
      const isCur = cur && cur.id === t.id;
      const badge = providerShort(t.provider);
      const extra = [];
      if (opts.playlistId) extra.push(`<button class="icon-btn sm" data-action="remove-from-playlist" data-id="${esc(opts.playlistId)}" data-track-id="${esc(t.id)}" title="Убрать из плейлиста">${icon('minus')}</button>`);
      if (opts.localRemove) extra.push(`<button class="icon-btn sm" data-action="remove-local" data-track-id="${esc(t.id)}" title="Удалить файл">${icon('trash')}</button>`);
      if (!NP.providers.canPlay(t) && t.externalUrl) extra.unshift(`<button class="icon-btn sm" data-action="open-external" data-track-id="${esc(t.id)}" title="Открыть в сервисе">${icon('external')}</button>`);
      return `<div class="track-row reveal ${isCur ? 'is-current' : ''}" data-track-id="${esc(t.id)}" role="button" tabindex="0" aria-label="Играть: ${esc(t.title)} — ${esc(t.artist)}">
        <div class="tr-index"><span class="tr-num">${i + 1}</span><span class="tr-play">${icon('play')}</span><span class="tr-bars"><i></i><i></i><i></i></span></div>
        <img class="tr-cover" src="${esc(NP.coverFor(t))}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'">
        <div class="tr-main">
          <div class="tr-title">${esc(t.title)}${t.provider ? ` ${providerChip(t)}` : ''}</div>
          <div class="tr-artist">${esc(t.artist)}</div>
        </div>
        <div class="tr-album">${esc(t.album || '')}</div>
        <div class="tr-badge">${esc(badge)}</div>
        <div class="tr-dur">${t.duration > 0 ? U.fmtTime(t.duration) : '—:—'}</div>
        <div class="tr-actions">${extra.join('')}
          <button class="icon-btn sm tr-like ${liked ? 'liked' : ''}" data-action="toggle-like" data-track-id="${esc(t.id)}" title="Мне нравится">${icon(liked ? 'heart-fill' : 'heart')}</button>
          <button class="icon-btn sm" data-action="track-menu" data-track-id="${esc(t.id)}" title="Ещё">${icon('dots')}</button>
        </div>
      </div>`;
    },

    /* ============================================================ SLIDERS */
    buildSliders() {
      const dur = () => NP.audio.getDuration() || 0;
      const progOpts = {
        value: 0,
        tip: (v) => U.fmtTime(v * dur()),
        onInput: (v, dragging) => { if (dragging) { this._seeking = true; this.previewSeek(v); } },
        onChange: (v) => { this._seeking = false; NP.player.seek(v * dur()); },
      };
      this.sliders.pb = NP.slider($('#pb-progress'), progOpts);
      this.sliders.np = NP.slider($('#np-progress'), progOpts);
      const volOpts = { value: NP.player.state.volume, tip: (v) => Math.round(v * 100) + '%', onInput: (v) => NP.player.setVolume(v) };
      this.sliders.vol = NP.slider($('#pb-volume'), volOpts);
      this.sliders.npVol = NP.slider($('#np-volume'), volOpts);
      this.syncVolume();
    },
    previewSeek(v) {
      const d = U.fmtTime(v * (NP.audio.getDuration() || 0));
      const a = $('#pb-time-cur'), b = $('#np-time-cur');
      if (a) a.textContent = d;
      if (b) b.textContent = d;
    },

    /* =============================================================== BUS */
    bindBus() {
      const bus = NP.bus;
      bus.on('player:track', (t) => { this.onTrack(t); });
      bus.on('player:state', () => { this.syncPlayState(); this.updateDocTitle(); });
      bus.on('player:time', (d) => this.onTime(d));
      bus.on('player:duration', (d) => this.onTime({ time: NP.audio.getTime(), duration: d }));
      bus.on('player:queue', () => { this.renderQueue(); this.refreshCurrentRows(); });
      bus.on('player:shuffle', () => this.syncModes());
      bus.on('player:repeat', () => this.syncModes());
      bus.on('player:liked', () => { this.syncLikes(); if (this.route.name === 'liked') this.renderView(); });
      bus.on('player:playlists', () => { this.renderSidebar(); if (this.route.name === 'library' || this.route.name === 'playlist') this.renderView(); });
      bus.on('player:volume', () => this.syncVolume());
      bus.on('player:speed', () => this.syncSpeed());
      bus.on('player:sleep', () => this.syncSleep());
      bus.on('player:theme', () => this.applyTheme(NP.player.state.theme));
      bus.on('player:visualizer', () => this.syncVisualizer());
      bus.on('player:settings', () => { this.applyAppearance(); this.syncSwitches(); });
      bus.on('player:eq', () => this.syncEqChips());
      bus.on('player:local', () => { if (this.route.name === 'local') this.renderView(); });
      bus.on('providers', () => {
        this.syncLocalShell();
        const gate = $('#gate');
        const wasGated = gate ? !gate.hidden : false;
        this.syncGate();
        this.renderSidebar();
        const r = this.route.name;
        if (r === 'integrations' || r === 'home' || r === 'library' || r === 'versions') this.renderView();
        if (r === 'search' && (this.searchQuery || '').trim()) { this.prepareSearch(this.searchQuery.trim()); this.startSearch(this.searchQuery.trim()); this.refreshSearchBody(); }
        if (wasGated && !this.gated) this.syncAll();
      });
    },

    syncAll() {
      this.applyTheme(NP.player.state.theme);
      this.applyAppearance();
      this.syncPlayState();
      this.syncVolume();
      this.syncSpeed();
      this.syncModes();
      this.syncSleep();
      this.syncVisualizer();
      this.syncLikes();
      const t = NP.player.current();
      if (t) this.onTrack(t); else { this.renderQueue(); this.renderLyricsPanel(); this.renderSoundPanel(); }
      this.syncSpeed();
      this.onTime({ time: NP.audio.getTime(), duration: NP.audio.getDuration(), buffered: 0 });
    },

    /* =============================================================== THEME */
    applyTheme(id) {
      const theme = NP.THEMES.find((t) => t.id === id) || NP.THEMES[0];
      document.documentElement.dataset.theme = theme.id;
      document.documentElement.style.colorScheme = theme.mode === 'light' ? 'light' : 'dark';
      const nameEl = $('#theme-pill-name'); if (nameEl) nameEl.textContent = theme.name;
      const dot = $('#theme-pill-dot'); if (dot) dot.style.background = theme.colors[0];
      let meta = document.querySelector('meta[name="theme-color"]');
      if (!meta) { meta = document.createElement('meta'); meta.name = 'theme-color'; document.head.appendChild(meta); }
      meta.content = theme.mode === 'light' ? '#f4f3ef' : '#0b0c0e';
      if (NP.bg) NP.bg.setTheme(theme.id);
    },
    applyAppearance() {
      const st = NP.player.state;
      document.documentElement.classList.toggle('reduce-motion', !!st.reduceMotion);
      document.documentElement.classList.toggle('no-bg-anim', !st.bgAnim);
      if (NP.bg) { NP.bg.setReduce(!!st.reduceMotion); NP.bg.setEnabled(!!st.bgAnim); }
    },
    syncVisualizer() {
      const mode = NP.player.state.visualizer || NP.visualizer.DEFAULT_MODE;
      if (this.npViz) { this.npViz.resize(); this.npViz.setMode(mode); }
      const m = NP.visualizer.MODES.find((x) => x.id === mode) || NP.visualizer.MODES[0];
      const lbl = $('#np-viz-label'); if (lbl) lbl.textContent = m.name;
      $$('[data-action="set-visualizer"], [data-studio-viz]').forEach((el) => {
        const v = el.dataset.viz || el.dataset.studioViz;
        el.classList.toggle('active', v === mode);
      });
    },

    /* ========================================================== PLAYER SYNC */
    syncPlayState() {
      const playing = !!(NP.player.state.playing);
      const app = $('#app');
      if (app) app.classList.toggle('is-playing', playing);
      const pbPlay = $('#pb-play'), npPlay = $('#np-play');
      if (pbPlay) pbPlay.innerHTML = icon(playing ? 'pause' : 'play');
      if (npPlay) npPlay.innerHTML = icon(playing ? 'pause' : 'play');
      this.refreshCurrentRows();
      this.updateDocTitle();
    },
    onTrack(track) {
      if (!track) {
        /* Плеер закрыт или очередь пуста: убираем данные трека из панелей. */
        const tb = $('#pb-title'), ta = $('#pb-artist'), nt = $('#np-title'), na = $('#np-artist');
        if (tb) tb.textContent = 'Tishora'; if (ta) ta.textContent = this.gated ? 'Подключите сервис' : 'Выберите трек';
        if (nt) nt.textContent = '—'; if (na) na.textContent = '—';
        ['#pb-cover', '#np-art', '#hero-disc-cover'].forEach((sel) => { const el = $(sel); if (el) el.src = 'assets/logo.svg?v=4'; });
        const npv = $('#np-lyrics'); if (npv) npv.innerHTML = '';
        this.syncLikes(); this.renderQueue(); this.refreshCurrentRows(); this.updateDocTitle();
        return;
      }
      const cover = NP.coverFor(track);
      const setImg = (sel, src) => { const el = $(sel); if (!el) return; el.src = src; };
      setImg('#pb-cover', cover); setImg('#np-art', cover); setImg('#hero-disc-cover', cover);
      const title = $('#pb-title'); if (title) title.textContent = track.title;
      const artist = $('#pb-artist'); if (artist) artist.textContent = track.artist;
      const npTitle = $('#np-title'); if (npTitle) npTitle.textContent = track.title;
      const npArtist = $('#np-artist'); if (npArtist) npArtist.textContent = track.artist;
      const npAlbum = $('#np-album'); if (npAlbum) npAlbum.textContent = track.album || 'Сингл';
      const npProv = $('#np-provider'); if (npProv) npProv.textContent = (NP.PROVIDERS_META[track.provider] || {}).name || 'Tishora';
      const npEyebrow = $('#np-eyebrow'); if (npEyebrow) npEyebrow.textContent = ((NP.PROVIDERS_META[track.provider] || {}).name || 'Tishora') + (track.year ? ' · ' + track.year : '');
      const npTop = $('#np-top-label'); if (npTop) npTop.textContent = 'Сейчас играет';
      const c1 = (track.colors && track.colors[0]) || '#3ef0c2', c2 = (track.colors && track.colors[1]) || '#8b5cf6';
      const np = $('#nowplaying');
      if (np) { np.style.setProperty('--tc1', c1); np.style.setProperty('--tc2', c2); }
      const backdrop = $('#np-backdrop');
      if (backdrop) backdrop.style.backgroundImage = `url("${String(cover).replace(/"/g, '%22')}")`;
      const halo = $('#np-art-halo'); if (halo) halo.style.background = `radial-gradient(circle at 30% 30%, ${c1}, transparent 60%), radial-gradient(circle at 70% 70%, ${c2}, transparent 60%)`;
      this.syncLikes();
      this.renderLyricsPanel();
      this.renderQueue();
      this.refreshCurrentRows();
      this.updateDocTitle();
      this._npLyricIdx = -2;
      this._lyrIdx = -2;
      this.updateLyrics(NP.audio.getTime());
      this.updateMediaArt();
      const dur = NP.audio.getDuration() || track.duration || 0;
      this.onTime({ time: NP.audio.getTime(), duration: dur, buffered: NP.audio.getBuffered() });
    },
    updateMediaArt() {},
    onTime(d) {
      if (!d) return;
      const dur = d.duration || 0;
      if (!this._seeking) {
        const p = dur > 0 ? U.clamp(d.time / dur, 0, 1) : 0;
        if (this.sliders.pb) { this.sliders.pb.set(p, true); this.sliders.pb.setBuffer(d.buffered || 0); }
        if (this.sliders.np) { this.sliders.np.set(p, true); this.sliders.np.setBuffer(d.buffered || 0); }
        const a = $('#pb-time-cur'), b = $('#np-time-cur');
        if (a) a.textContent = U.fmtTime(d.time);
        if (b) b.textContent = U.fmtTime(d.time);
      }
      const c = $('#pb-time-dur'), e = $('#np-time-dur');
      if (c) c.textContent = U.fmtTime(dur);
      if (e) e.textContent = U.fmtTime(dur);
      this.updateLyrics(d.time || 0);
    },
    syncVolume() {
      const st = NP.player.state, v = st.muted ? 0 : st.volume;
      if (this.sliders.vol) this.sliders.vol.set(v, true);
      if (this.sliders.npVol) this.sliders.npVol.set(v, true);
      const name = st.muted || v < 0.005 ? 'volume-x' : (v < 0.5 ? 'volume-1' : 'volume-2');
      ['#pb-mute', '#np-mute'].forEach((sel) => {
        const b = $(sel); if (!b) return;
        const t = b.querySelector('[data-icon]') || b;
        t.innerHTML = icon(name);
        b.classList.toggle('muted', !!st.muted || v < 0.005);
      });
    },
    syncSpeed() {
      const s = NP.player.state.speed || 1;
      const lbl = $('#np-speed-label'); if (lbl) lbl.textContent = (Math.round(s * 100) / 100).toString().replace(/^(\d)$/, '$1.0') + '×';
      $$('[data-action="set-speed"]').forEach((el) => el.classList.toggle('active', Number(el.dataset.speed) === s));
    },
    syncModes() {
      const st = NP.player.state;
      const sh = $('#pb-shuffle'), npSh = $('#np-shuffle');
      if (sh) sh.classList.toggle('active', !!st.shuffle);
      if (npSh) npSh.classList.toggle('active', !!st.shuffle);
      const rp = $('#pb-repeat'), nrp = $('#np-repeat');
      const iconName = st.repeat === 'one' ? 'repeat-1' : 'repeat';
      [rp, nrp].forEach((b) => {
        if (!b) return;
        b.classList.toggle('active', st.repeat !== 'off');
        const t = b.querySelector('[data-icon]') || b;
        t.innerHTML = icon(iconName);
      });
    },
    syncSleep() {
      const s = NP.player.state.sleep;
      $$('[data-action="sleep-set"]').forEach((el) => {
        const m = el.dataset.minutes;
        const on = s && ((m === 'end' && s.mode === 'end') || (s.mode === 'minutes' && Number(m) === s.minutes));
        el.classList.toggle('active', !!on);
      });
      const lbl = $('#sleep-val');
      if (lbl) {
        if (!s) lbl.textContent = '';
        else if (s.mode === 'end') lbl.textContent = 'после трека';
        else { const m = Math.max(0, Math.ceil((s.until - Date.now()) / 60000)); lbl.textContent = '≈ ' + m + ' мин'; }
      }
    },
    syncLikes() {
      $$('[data-action="toggle-like"]').forEach((btn) => {
        const id = btn.dataset.trackId || (NP.player.current() && NP.player.current().id);
        const liked = id ? NP.player.isLiked(id) : false;
        btn.classList.toggle('liked', liked);
        const t = btn.querySelector('[data-icon]') || btn;
        if (t) t.innerHTML = icon(liked ? 'heart-fill' : 'heart');
      });
      const lc = $('#nav-liked-count');
      if (lc) lc.textContent = (NP.player.state.liked || []).length ? String(NP.player.state.liked.length) : '';
    },
    syncEqChips() {
      const eq = NP.player.state.eq || [];
      const presets = NP.audio.EQ_PRESETS || {};
      let active = '';
      Object.keys(presets).forEach((k) => { if (presets[k].every((v, i) => v === eq[i])) active = k; });
      $$('#drawer-sound [data-action="eq-preset"]').forEach((el) => el.classList.toggle('active', el.dataset.preset === active && NP.player.state.eqEnabled));
    },
    syncSwitches() {
      const st = NP.player.state;
      $$('[data-action="toggle-bg-anim"], [data-studio-toggle="bgAnim"], [data-setting-toggle="bgAnim"]').forEach((el) => {
        el.classList.toggle('on', !!st.bgAnim); el.setAttribute('aria-checked', String(!!st.bgAnim));
      });
      $$('[data-action="toggle-reduce-motion"], [data-studio-toggle="reduceMotion"], [data-setting-toggle="reduceMotion"]').forEach((el) => {
        el.classList.toggle('on', !!st.reduceMotion); el.setAttribute('aria-checked', String(!!st.reduceMotion));
      });
    },
    refreshCurrentRows() {
      const cur = NP.player.current();
      const curId = cur && cur.id;
      $$('.track-row.is-current').forEach((row) => { if (!curId || row.dataset.trackId !== curId) row.classList.remove('is-current'); });
      if (curId) $$('.track-row[data-track-id="' + (window.CSS && CSS.escape ? CSS.escape(curId) : curId) + '"]').forEach((row) => row.classList.add('is-current'));
    },

    /* ========================================================== NOW PLAYING */
    openNowPlaying() {
      if (this.guardGate()) return;
      if (!NP.player.current()) { NP.toast('Сначала выберите трек', { type: 'info', sub: 'Нажмите на трек в библиотеке или поиске' }); return; }
      this.nowPlayingOpen = true;
      const np = $('#nowplaying');
      np.classList.add('open'); np.setAttribute('aria-hidden', 'false');
      const app = $('#app'); if (app) app.classList.add('np-open');
      this._npLyricIdx = -2;
      if (this.npViz) { setTimeout(() => { this.npViz.resize(); this.npViz.setMode(NP.player.state.visualizer); }, 80); }
      this.updateLyrics(NP.audio.getTime());
      document.body.classList.add('np-visible');
    },
    closeNowPlaying() {
      this.nowPlayingOpen = false;
      const np = $('#nowplaying');
      if (np) { np.classList.remove('open'); np.setAttribute('aria-hidden', 'true'); }
      const app = $('#app'); if (app) app.classList.remove('np-open');
      document.body.classList.remove('np-visible');
    },

    /* =============================================================== DRAWER */
    openDrawer(tab) {
      if (this.guardGate()) return;
      if (tab) this.drawerTab = tab;
      const app = $('#app');
      app.classList.remove('drawer-closed'); app.classList.add('drawer-open');
      this.syncDrawerTabs();
      if (tab === 'lyrics') { this.renderLyricsPanel(); }
      if (tab === 'sound') { this.renderSoundPanel(); }
      if (tab === 'queue') { this.renderQueue(); }
    },
    closeDrawer() {
      const app = $('#app');
      app.classList.add('drawer-closed'); app.classList.remove('drawer-open');
    },
    toggleDrawer(tab) {
      if (this.guardGate()) return;
      const app = $('#app');
      const isClosed = app.classList.contains('drawer-closed');
      if (isClosed) this.openDrawer(tab || this.drawerTab);
      else if (tab && tab !== this.drawerTab) { this.drawerTab = tab; this.syncDrawerTabs(); this.syncDrawerPanels(); }
      else this.closeDrawer();
    },
    syncDrawerTabs() {
      $$('.drawer-tab').forEach((b) => b.classList.toggle('active', b.dataset.drawer === this.drawerTab));
      this.syncDrawerPanels();
    },
    syncDrawerPanels() {
      $$('.drawer-panel').forEach((p) => p.classList.toggle('active', p.dataset.panel === this.drawerTab));
      if (this.drawerTab === 'lyrics') { this._lyrIdx = -2; this.renderLyricsPanel(); }
      if (this.drawerTab === 'sound' && !$('#drawer-sound').dataset.ready) this.renderSoundPanel();
      if (this.drawerTab === 'queue') this.renderQueue();
    },
    setDrawerTab(tab) {
      this.drawerTab = tab;
      this.openDrawer(tab);
    },
    ensureDrawerFor(tab) {
      if (this.guardGate()) return;
      const app = $('#app');
      if (app.classList.contains('drawer-closed')) this.openDrawer(tab);
      else if (this.drawerTab !== tab) { this.drawerTab = tab; this.syncDrawerTabs(); this.renderLyricsPanel(); }
    },
    renderQueue() {
      const box = $('#drawer-queue');
      if (!box) return;
      const st = NP.player.state;
      const q = st.queue || [], idx = st.index || 0, cur = q[idx];
      const ctx = st.context;
      const upcoming = q.slice(idx + 1);
      const nowHTML = cur ? `<div class="q-item q-now" data-queue-index="${idx}">
          <span class="q-bars"><i></i><i></i><i></i><i></i></span>
          <img class="q-cover" src="${esc(NP.coverFor(cur))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'">
          <div class="q-main"><div class="q-title">${esc(cur.title)}</div><div class="q-artist">${esc(cur.artist)}</div></div>
          <span class="q-dur">${cur.duration > 0 ? U.fmtTime(cur.duration) : ''}</span>
        </div>` : '';
      box.innerHTML = `
        <div class="queue-top">
          <div class="queue-ctx"><span>Источник</span><b>${esc((ctx && ctx.name) || 'Очередь')}</b></div>
          <button class="btn xs ghost" data-action="queue-clear" title="Оставить только текущий трек">${icon('trash')}Очистить</button>
        </div>
        <div class="queue-label"><span>Сейчас играет</span></div>
        ${nowHTML || emptyState('queue', 'Очередь пуста', 'Выберите трек в библиотеке')}
        <div class="queue-label"><span>Далее</span><span>${tracksWord(upcoming.length)}</span></div>
        <div class="queue-list" id="queue-list">
          ${upcoming.map((t, k) => { const i = idx + 1 + k; return `<div class="q-item" draggable="true" data-queue-index="${i}" data-track-id="${esc(t.id)}">
            <span class="q-drag">${icon('drag')}</span>
            <img class="q-cover" src="${esc(NP.coverFor(t))}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'">
            <div class="q-main"><div class="q-title">${esc(t.title)}</div><div class="q-artist">${esc(t.artist)}</div></div>
            <span class="q-dur">${t.duration > 0 ? U.fmtTime(t.duration) : ''}</span>
            <button class="icon-btn sm q-remove" data-action="queue-remove" data-index="${i}" title="Убрать из очереди">${icon('x')}</button>
          </div>`; }).join('')}
        </div>
        ${upcoming.length ? '' : `<div class="queue-end">${icon('sparkles')}<p>Очередь закончилась.<br>Добавьте треки из библиотеки или поиска.</p></div>`}
      `;
    },
    renderLyricsPanel() {
      const box = $('#drawer-lyrics');
      if (!box) return;
      const t = NP.player.current();
      if (!t) { box.innerHTML = emptyState('mic', 'Нет активного трека', 'Включите трек, чтобы увидеть текст'); return; }
      const lines = NP.LYRICS[t.id];
      this._lyrTrack = t.id; this._lyrIdx = -2;
      if (!lines) {
        box.innerHTML = `<div class="lyrics-empty">${icon('mic')}<b>Текст недоступен</b><p>Для треков из сервисов текст открывается в самом сервисе.</p>${t.externalUrl ? `<button class="btn sm ghost" data-action="open-external" data-track-id="${esc(t.id)}">${icon('external')}Открыть в сервисе</button>` : ''}</div>`;
        return;
      }
      box.innerHTML = `<div class="lyrics-head"><b>${esc(t.title)}</b><span>${esc(t.artist)}</span></div>
        <div class="lyrics-scroll" id="lyrics-scroll">${lines.map((l, i) => `<button class="lyr-line" data-action="lyric-seek" data-time="${l.t}">${esc(l.text)}</button>`).join('')}<div class="lyrics-pad"></div></div>`;
      this.updateLyrics(NP.audio.getTime());
    },
    renderSoundPanel() {
      const box = $('#drawer-sound');
      if (!box) return;
      const st = NP.player.state;
      const freqs = NP.audio.EQ_FREQS || [];
      const eq = st.eq || [];
      const presets = NP.audio.EQ_PRESETS || {};
      let active = '';
      Object.keys(presets).forEach((k) => { if (presets[k].every((v, i) => v === eq[i])) active = k; });
      box.innerHTML = `
        <div class="sound-sec">
          <div class="sound-head"><h3>Эквалайзер</h3><button class="switch ${st.eqEnabled ? 'on' : ''}" data-action="toggle-eq" role="switch" aria-checked="${st.eqEnabled}" aria-label="Включить эквалайзер"><i></i></button></div>
          <div class="eq-presets">${Object.keys(presets).map((k) => `<button class="chip sm ${active === k && st.eqEnabled ? 'active' : ''}" data-action="eq-preset" data-preset="${k}">${EQ_NAMES[k] || k}</button>`).join('')}</div>
          <div class="eq-bands">
            ${freqs.map((f, i) => `<div class="eq-band-wrap"><span class="eq-val" data-eq-val="${i}">${eq[i] > 0 ? '+' + eq[i] : eq[i]}</span><input class="eq-band" type="range" min="-12" max="12" step="1" value="${eq[i]}" data-eq-band="${i}" aria-label="${EQ_LABELS[i]} Гц"></div>`).join('')}
          </div>
          <div class="eq-labels">${EQ_LABELS.map((l) => `<span>${l}</span>`).join('')}</div>
        </div>
        <div class="sound-sec">
          <div class="sound-head"><h3>Кроссфейд</h3><span class="sound-val" id="xfade-val">${st.crossfade || 0} с</span></div>
          <div class="slider sound-slider" id="xfade-slider"><div class="slider-track"><div class="slider-fill"></div></div><div class="slider-thumb"></div></div>
          <p class="sound-hint">Плавно перетекает в следующий трек очереди</p>
        </div>
        <div class="sound-sec">
          <div class="sound-head"><h3>Скорость</h3></div>
          <div class="chip-row">${SPEEDS.map((s) => `<button class="chip sm ${st.speed === s ? 'active' : ''}" data-action="set-speed" data-speed="${s}">${s.toFixed(2).replace(/0$/, '')}×</button>`).join('')}</div>
        </div>
        <div class="sound-sec">
          <div class="sound-head"><h3>Таймер сна</h3><span class="sound-val" id="sleep-val"></span></div>
          <div class="chip-row">${[15, 30, 45, 60, 90].map((m) => `<button class="chip sm" data-action="sleep-set" data-minutes="${m}">${m} мин</button>`).join('')}<button class="chip sm" data-action="sleep-set" data-minutes="end">Конец трека</button><button class="chip sm" data-action="sleep-set" data-minutes="0">Выкл</button></div>
        </div>
        <div class="sound-sec">
          <div class="sound-head"><h3>Визуализатор</h3></div>
          <div class="chip-row">${NP.visualizer.MODES.map((m) => `<button class="chip sm ${st.visualizer === m.id ? 'active' : ''}" data-action="set-visualizer" data-viz="${m.id}">${m.name}</button>`).join('')}</div>
        </div>
        <div class="sound-sec sound-toggles">
          <label class="toggle-row"><span>Фоновая анимация</span><button class="switch ${st.bgAnim ? 'on' : ''}" data-action="toggle-bg-anim" role="switch" aria-checked="${st.bgAnim}"><i></i></button></label>
          <label class="toggle-row"><span>Меньше движения</span><button class="switch ${st.reduceMotion ? 'on' : ''}" data-action="toggle-reduce-motion" role="switch" aria-checked="${st.reduceMotion}"><i></i></button></label>
        </div>`;
      box.dataset.ready = '1';
      this.bindSoundPanel();
      this.syncSleep();
      this.syncEqChips();
      this.syncSwitches();
    },
    bindSoundPanel() {
      const box = $('#drawer-sound');
      if (!box) return;
      $$('.eq-band', box).forEach((inp) => {
        inp.addEventListener('input', () => {
          const bands = $$('.eq-band', box).map((x) => Number(x.value));
          const i = Number(inp.dataset.eqBand);
          const v = box.querySelector('[data-eq-val="' + i + '"]');
          if (v) v.textContent = bands[i] > 0 ? '+' + bands[i] : String(bands[i]);
          NP.player.setEQ(bands);
          this.syncEqChips();
        });
        inp.addEventListener('change', () => NP.player.persist());
      });
      const xf = $('#xfade-slider');
      if (xf) {
        const st = NP.player.state;
        this.sliders.xfade = NP.slider(xf, {
          value: (st.crossfade || 0) / 12,
          onInput: (v) => { const lbl = $('#xfade-val'); if (lbl) lbl.textContent = Math.round(v * 12) + ' с'; },
          onChange: (v) => { const sec = Math.round(v * 12); NP.player.setCrossfade(sec); const lbl = $('#xfade-val'); if (lbl) lbl.textContent = sec + ' с'; },
        });
      }
    },

    /* =============================================================== LYRICS */
    updateLyrics(time) {
      const t = NP.player.current();
      if (!t) return;
      const lines = NP.LYRICS[t.id];
      if (!lines) { this.updateNowLyrics(time, t, null); return; }
      let idx = -1;
      for (let i = 0; i < lines.length; i++) { if (lines[i].t <= time + 0.2) idx = i; else break; }
      if (this._lyrTrack === t.id && idx !== this._lyrIdx) {
        this._lyrIdx = idx;
        const box = $('#lyrics-scroll');
        if (box) {
          $$('.lyr-line', box).forEach((el, i) => { el.classList.toggle('active', i === idx); el.classList.toggle('past', i < idx); });
          const act = box.querySelector('.lyr-line.active');
          if (act && this.drawerTab === 'lyrics') {
            const top = act.offsetTop - box.clientHeight * 0.42;
            try { box.scrollTo({ top: Math.max(0, top), behavior: 'smooth' }); } catch (e) { box.scrollTop = Math.max(0, top); }
          }
        }
      }
      this.updateNowLyrics(time, t, lines);
    },
    updateNowLyrics(time, t, lines) {
      const el = $('#np-lyrics');
      if (!el) return;
      if (!lines) {
        if (this._npLyricTrack !== t.id) {
          this._npLyricTrack = t.id; this._npLyricIdx = -1;
          el.innerHTML = `<div class="np-lyr-note">${icon('external')}<span>Текст доступен в сервисе-источнике</span></div>`;
        }
        return;
      }
      let idx = -1;
      for (let i = 0; i < lines.length; i++) { if (lines[i].t <= time + 0.2) idx = i; else break; }
      if (this._npLyricTrack === t.id && idx === this._npLyricIdx) return;
      this._npLyricTrack = t.id; this._npLyricIdx = idx;
      const win = [];
      const from = idx < 0 ? 0 : idx - 1;
      for (let k = from; k <= from + 3; k++) { if (lines[k] && (idx >= 0 || k <= 2)) win.push({ k, ...lines[k] }); }
      el.innerHTML = win.map((l) => `<button class="np-lyr ${l.k === idx ? 'active' : (l.k < idx ? 'past' : '')}" data-action="lyric-seek" data-time="${l.t}">${esc(l.text)}</button>`).join('');
    },

    /* ================================================================ EVENTS */
    bindGlobal() {
      // topbar search
      const top = $('#top-search-input');
      if (top) {
        const run = U.debounce(() => this.setSearch(top.value), 160);
        top.addEventListener('input', run);
        top.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); top.blur(); } if (e.key === 'Escape') { top.value = ''; this.setSearch(''); top.blur(); } });
      }
      const view = $('#view');
      if (view) {
        view.addEventListener('input', (e) => {
          if (e.target && e.target.id === 'search-input') {
            const v = e.target.value;
            clearTimeout(this._viewSearchTimer);
            this._viewSearchTimer = setTimeout(() => this.setSearch(v), 120);
          }
        });
        view.addEventListener('keydown', (e) => {
          if (e.target && e.target.id === 'search-input' && e.key === 'Escape') { e.target.value = ''; this.setSearch(''); }
        });
      }
      // global click delegation
      document.addEventListener('click', (e) => this.onClick(e));
      document.addEventListener('keydown', (e) => this.onKey(e));
      // queue drag & drop
      const drawer = $('#drawer');
      if (drawer) {
        let dragFrom = null;
        drawer.addEventListener('dragstart', (e) => {
          const item = e.target.closest ? e.target.closest('.q-item[draggable="true"]') : null;
          if (!item) return;
          dragFrom = Number(item.dataset.queueIndex);
          item.classList.add('dragging');
          try { e.dataTransfer.setData('text/plain', String(dragFrom)); e.dataTransfer.effectAllowed = 'move'; } catch (err) {}
        });
        drawer.addEventListener('dragend', (e) => { $$('.q-item.dragging, .q-item.drag-over', drawer).forEach((x) => x.classList.remove('dragging', 'drag-over')); dragFrom = null; });
        drawer.addEventListener('dragover', (e) => {
          if (dragFrom == null) return;
          const item = e.target.closest ? e.target.closest('.q-item[draggable="true"]') : null;
          if (!item) return;
          e.preventDefault();
          $$('.q-item.drag-over', drawer).forEach((x) => { if (x !== item) x.classList.remove('drag-over'); });
          item.classList.add('drag-over');
        });
        drawer.addEventListener('drop', (e) => {
          if (dragFrom == null) return;
          const item = e.target.closest ? e.target.closest('.q-item[draggable="true"]') : null;
          if (!item) return;
          e.preventDefault();
          const to = Number(item.dataset.queueIndex);
          const from = dragFrom; dragFrom = null;
          if (from !== to) NP.player.reorderQueue(from, to);
        });
      }
      // file input
      const fi = $('#file-input');
      if (fi) fi.addEventListener('change', () => { if (fi.files && fi.files.length) NP.player.importFiles(fi.files); fi.value = ''; });
      // window drag & drop files
      let dragDepth = 0;
      const overlay = $('#drop-overlay');
      window.addEventListener('dragenter', (e) => {
        if (!e.dataTransfer || Array.from(e.dataTransfer.types || []).indexOf('Files') < 0) return;
        dragDepth++;
        if (overlay) overlay.classList.add('show');
      });
      window.addEventListener('dragover', (e) => { if (e.dataTransfer && Array.from(e.dataTransfer.types || []).indexOf('Files') >= 0) e.preventDefault(); });
      window.addEventListener('dragleave', () => { dragDepth = Math.max(0, dragDepth - 1); if (!dragDepth && overlay) overlay.classList.remove('show'); });
      window.addEventListener('drop', (e) => {
        if (!e.dataTransfer || !e.dataTransfer.files || !e.dataTransfer.files.length) return;
        e.preventDefault();
        dragDepth = 0;
        if (overlay) overlay.classList.remove('show');
        NP.player.importFiles(e.dataTransfer.files);
      });
      // media query: drawer default
      this.autoDrawer();
    },
    autoDrawer() {
      const w = window.innerWidth;
      const app = $('#app');
      if (!app) return;
      if (w >= 1360) { if (!this._drawerTouched) { app.classList.remove('drawer-closed'); app.classList.add('drawer-open'); } }
      else if (w < 1100) { if (!this._drawerTouched) { app.classList.add('drawer-closed'); app.classList.remove('drawer-open'); } }
    },
    /* Действия, которые нельзя выполнять, пока плеер закрыт. */
    gateAllows(name) {
      if (!this.gated) return true;
      return ['open-settings','open-shortcuts','open-theme-studio','open-profile','open-palette','open-integration','set-theme','copy-text','provider-steps','provider-close-steps','connect-provider','yandex-login','connect-yandex-token','sync-provider','disconnect-provider','search-clear','retry-search','toggle-bg-anim','toggle-reduce-motion','toggle-eq','eq-preset','set-visualizer','toggle-drawer','toggle-fullscreen','update-open','update-check','update-install','update-later'].indexOf(name) >= 0
        && !(this.gated && (name === 'toggle-drawer'));
    },
    onClick(e) {
      const gateCard = e.target.closest ? e.target.closest('[data-gate]') : null;
      if (gateCard) { e.preventDefault(); e.stopPropagation(); this.openProviderSetup(gateCard.dataset.gate); return; }
      if (e.target.closest('.ctx-menu') || e.target.closest('.palette')) return;
      const actEl = e.target.closest('[data-action]');
      if (actEl) {
        const name = actEl.dataset.action;
        if (this.gated && !this.gateAllows(name)) {
          if (name !== 'toggle-drawer') {
            const blocked = ['toggle-play','prev','next','toggle-shuffle','cycle-repeat','toggle-mute','toggle-like','open-nowplaying','toggle-queue','toggle-lyrics','set-drawer','close-drawer','queue-clear','queue-remove','lyric-seek','cycle-speed','set-speed','cycle-visualizer','toggle-fullscreen','sleep-set','open-sleep','play-playlist','shuffle-playlist','play-album','shuffle-album','play-liked','shuffle-liked','play-artist','shuffle-artist','play-genre','shuffle-genre','shuffle-all','play-all-library','play-library-smart','play-local','play-from-list','import-files','remove-local','clear-local','track-menu','open-external','new-playlist','edit-playlist','delete-playlist','remove-from-playlist','close-nowplaying'];
            if (blocked.indexOf(name) >= 0) { e.preventDefault(); e.stopPropagation(); this.syncGate(); return; }
          } else { e.preventDefault(); e.stopPropagation(); return; }
        }
        const fn = this.actions[name];
        if (fn) {
          if (actEl.tagName === 'A') e.preventDefault();
          e.stopPropagation();
          try { fn.call(this, actEl, e); }
          catch (err) { console.error('[action]', name, err); NP.toast('Что-то пошло не так', { type: 'error', sub: String((err && err.message) || err) }); }
          return;
        }
      }
      const qItem = e.target.closest ? e.target.closest('.q-item') : null;
      if (qItem && qItem.closest('#drawer-queue')) {
        if (e.target.closest('button')) return;
        const i = Number(qItem.dataset.queueIndex);
        if (!isNaN(i)) this.playQueueIndex(i);
        return;
      }
      const row = e.target.closest ? e.target.closest('.track-row') : null;
      if (row && !e.target.closest('button, a, input')) { this.playRow(row); return; }
    },
    playRow(row) {
      if (this.guardGate()) return;
      const listEl = row.closest('[data-list-key]');
      const key = listEl && listEl.dataset.listKey;
      const entry = key && this.lists[key];
      const id = row.dataset.trackId;
      if (entry) {
        const idx = entry.tracks.findIndex((t) => t.id === id);
        if (idx >= 0) { NP.player.playContext(entry.tracks, idx, entry.context); return; }
      }
      const t = NP.getTrack(id);
      if (t) NP.player.playTrack(t);
    },
    playQueueIndex(i) {
      if (this.guardGate()) return;
      const st = NP.player.state;
      if (!st.queue[i]) return;
      st.index = i;
      NP.player.emit('queue');
      NP.player.activate(st.queue[i], true);
      NP.player.persist();
    },
    onKey(e) {
      if (e.defaultPrevented) return;
      if (this._paletteOpen) return; // palette handles its own keys
      const typing = U.isTyping(e);
      const ctrl = e.ctrlKey || e.metaKey;
      if (ctrl && (e.key === 'k' || e.key === 'K' || e.key === 'л' || e.key === 'Л')) { e.preventDefault(); this.openPalette(); return; }
      if (e.key === 'Escape') {
        if (this.openMenuEl) { this.closeMenu(); return; }
        if (NP.closeTopModal && NP.closeTopModal()) return;
        if (this.nowPlayingOpen) { this.closeNowPlaying(); return; }
        if ($('#app').classList.contains('sidebar-open')) { this.closeSidebar(); return; }
        return;
      }
      if (this.gated) return;
      if (ctrl && (e.key === 'f' || e.key === 'F' || e.key === 'а' || e.key === 'А')) { e.preventDefault(); const top = $('#top-search-input'); if (top) { top.focus(); top.select(); } return; }
      const inSlider = e.target && e.target.classList && e.target.classList.contains('slider');
      if (inSlider && (e.key === 'ArrowLeft' || e.key === 'ArrowRight' || e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
        e.preventDefault();
        const max = Number(e.target.getAttribute('aria-valuemax') || 100) / 100;
        const cur = this._seekValue();
        const step = 0.05;
        if (e.target.id === 'pb-progress' || e.target.id === 'np-progress') {
          NP.player.seek(U.clamp(NP.audio.getTime() + (e.key === 'ArrowLeft' || e.key === 'ArrowDown' ? -5 : 5), 0, NP.audio.getDuration()));
        } else {
          NP.player.setVolume(U.clamp(NP.player.state.volume + (e.key === 'ArrowRight' || e.key === 'ArrowUp' ? step : -step), 0, 1));
        }
        return;
      }
      if (typing) return;
      if (e.code === 'Space') { e.preventDefault(); NP.player.toggle(); return; }
      if (e.key === 'ArrowRight' && !e.altKey) { NP.player.seek(Math.min(NP.audio.getDuration() || 1e9, NP.audio.getTime() + 5)); return; }
      if (e.key === 'ArrowLeft' && !e.altKey) { NP.player.seek(Math.max(0, NP.audio.getTime() - 5)); return; }
      if (e.key === 'ArrowUp') { e.preventDefault(); NP.player.setVolume(NP.player.state.volume + 0.05); return; }
      if (e.key === 'ArrowDown') { e.preventDefault(); NP.player.setVolume(NP.player.state.volume - 0.05); return; }
      if (e.key === 'Enter' && e.target && e.target.classList && e.target.classList.contains('track-row')) { e.preventDefault(); this.playRow(e.target); return; }
      if (ctrl || e.altKey) return;
      const k = e.key.toLowerCase();
      if (k === 'm' || k === 'ь') { NP.player.toggleMute(); }
      else if (k === 'l' || k === 'д') { NP.player.toggleLike(); }
      else if (k === 's' || k === 'ы') { NP.player.toggleShuffle(); }
      else if (k === 'r' || k === 'к') { NP.player.cycleRepeat(); }
      else if (k === 'q' || k === 'й') { this.toggleDrawer('queue'); }
      else if (k === 'f' || k === 'а') { if (this.nowPlayingOpen) this.closeNowPlaying(); else this.openNowPlaying(); }
      else if (k === 'n' || k === 'т') { NP.player.next(true); }
      else if (k === 'p' || k === 'з') { NP.player.prev(); }
      else if (k === '/') { e.preventDefault(); const top = $('#top-search-input'); if (top) { top.focus(); top.select(); } }
    },
    sliderFocus(e) { return false; },
    _seekValue() { return 0; },
  });

  /* ================================================================ ACTIONS */
  ui.action('history-back', function () { this.back(); });
  ui.action('history-forward', function () { this.forward(); });
  ui.action('open-sidebar', function () { $('#app').classList.add('sidebar-open'); });
  ui.action('close-sidebar', function () { this.closeSidebar(); });
  ui.action('cycle-theme', function () {
    const list = NP.THEMES, cur = NP.player.state.theme;
    const i = list.findIndex((t) => t.id === cur);
    const next = list[(i + 1) % list.length];
    NP.player.setTheme(next.id);
    NP.toast('Тема: ' + next.name, { type: 'spark', sub: next.ru, duration: 1700 });
  });
  ui.action('toggle-drawer', function (el) { this._drawerTouched = true; this.toggleDrawer(el.dataset.drawerTab || null); });
  ui.action('close-drawer', function () { this._drawerTouched = true; this.closeDrawer(); });
  ui.action('toggle-queue', function () { this._drawerTouched = true; if (this.nowPlayingOpen) this.closeNowPlaying(); this.ensureDrawerFor('queue'); });
  ui.action('toggle-lyrics', function () { this._drawerTouched = true; if (this.nowPlayingOpen) this.closeNowPlaying(); this.ensureDrawerFor('lyrics'); });
  ui.action('set-drawer', function (el) { this._drawerTouched = true; this.setDrawerTab(el.dataset.drawerTab); });
  ui.action('toggle-play', function () { NP.player.toggle(); });
  ui.action('prev', function () { NP.player.prev(); });
  ui.action('next', function () { NP.player.next(true); });
  ui.action('toggle-shuffle', function () { NP.player.toggleShuffle(); });
  ui.action('cycle-repeat', function () { NP.player.cycleRepeat(); });
  ui.action('toggle-mute', function () { NP.player.toggleMute(); });
  ui.action('toggle-like', function (el) { NP.player.toggleLike(el.dataset.trackId || null); });
  ui.action('open-nowplaying', function () { this.openNowPlaying(); });
  ui.action('close-nowplaying', function () { this.closeNowPlaying(); });
  ui.action('open-theme-studio', function () { this.openThemeStudio(); });
  ui.action('open-settings', function () { this.openSettings(); });
  ui.action('open-shortcuts', function () { this.openShortcuts(); });
  ui.action('open-sleep', function () { this.openSleep(); });
  ui.action('open-profile', function () { this.openProfile(); });
  ui.action('open-palette', function () { this.openPalette(); });
  ui.action('toggle-fullscreen', function () { this.toggleFullscreen(); });
  ui.action('cycle-speed', function () {
    const cur = NP.player.state.speed || 1;
    const next = SPEEDS[(SPEEDS.indexOf(cur) + 1) % SPEEDS.length];
    NP.player.setSpeed(next);
    NP.toast('Скорость: ' + next + '×', { type: 'info', duration: 1400 });
  });
  ui.action('set-speed', function (el) { NP.player.setSpeed(Number(el.dataset.speed)); });
  ui.action('cycle-visualizer', function () {
    const list = NP.visualizer.MODES, cur = NP.player.state.visualizer;
    const i = list.findIndex((m) => m.id === cur);
    const next = list[(i + 1) % list.length];
    NP.player.setVisualizer(next.id);
    NP.toast('Визуализатор: ' + next.name, { type: 'spark', duration: 1400 });
  });
  ui.action('set-visualizer', function (el) { NP.player.setVisualizer(el.dataset.viz); });
  ui.action('toggle-bg-anim', function () { NP.player.setBgAnim(!NP.player.state.bgAnim); });
  ui.action('toggle-reduce-motion', function () { NP.player.setReduceMotion(!NP.player.state.reduceMotion); });
  ui.action('toggle-eq', function () { NP.player.setEQEnabled(!NP.player.state.eqEnabled); const sw = $('#drawer-sound [data-action="toggle-eq"]'); if (sw) { sw.classList.toggle('on', NP.player.state.eqEnabled); sw.setAttribute('aria-checked', String(NP.player.state.eqEnabled)); } this.syncEqChips(); });
  ui.action('eq-preset', function (el) {
    const bands = (NP.audio.EQ_PRESETS[el.dataset.preset] || NP.audio.EQ_PRESETS.flat).slice();
    if (!NP.player.state.eqEnabled) NP.player.setEQEnabled(true);
    NP.player.setEQ(bands);
    const box = $('#drawer-sound');
    if (box) {
      $$('.eq-band', box).forEach((inp, i) => { inp.value = bands[i]; });
      $$('[data-eq-val]', box).forEach((v, i) => { v.textContent = bands[i] > 0 ? '+' + bands[i] : String(bands[i]); });
      const sw = box.querySelector('[data-action="toggle-eq"]'); if (sw) { sw.classList.add('on'); sw.setAttribute('aria-checked', 'true'); }
    }
    this.syncEqChips();
    NP.toast('Эквалайзер: ' + (EQ_NAMES[el.dataset.preset] || el.dataset.preset), { type: 'info', duration: 1400 });
  });
  ui.action('sleep-set', function (el) {
    const m = el.dataset.minutes;
    const n = m === 'end' ? 'end' : Number(m);
    NP.player.setSleep(n === 0 ? 0 : n);
    this.syncSleep();
  });
  ui.action('lyric-seek', function (el) { NP.player.seek(Number(el.dataset.time) || 0); });
  ui.action('queue-clear', function () { NP.player.clearUpcoming(); });
  ui.action('queue-remove', function (el) { NP.player.removeFromQueue(Number(el.dataset.index)); });

  /* ------------------------------------------------- окно без рамки (Tishora.exe) */
  function windowBusy() { return !(window.pywebview && window.pywebview.api); }
  function setMaximized(on) { document.documentElement.classList.toggle('win-maximized', !!on); }
  ui.syncMaximized = function (on) { setMaximized(on); };
  ui.action('win-minimize', function () { if (windowBusy()) return; try { eval(0); } catch (e) {} if (window.pywebview && window.pywebview.api) window.pywebview.api.window_cmd('minimize'); });
  ui.action('win-maximize', function () {
    if (windowBusy()) return;
    if (window.pywebview && window.pywebview.api) window.pywebview.api.window_cmd('toggle-maximize').then((r) => { if (r && r.ok) setMaximized(!!r.maximized); }).catch(() => {});
  });
  ui.action('win-close', function () { if (windowBusy()) return; if (window.pywebview && window.pywebview.api) window.pywebview.api.window_cmd('close'); });

  /* Перетаскивание безрамочного окна за собственную панель (как mouse drag в pywebview). */
  (function bindWindowDrag() {
    const bar = document.getElementById('titlebar');
    if (!bar) return;
    let drag = null;
    const onMove = (ev) => {
      if (!drag) return;
      const x = ev.screenX - drag.offX, y = ev.screenY - drag.offY;
      if (!window.pywebview || !window.pywebview._jsApiCallback) return;
      if (Math.abs(x - drag.lastX) < 1 && Math.abs(y - drag.lastY) < 1) return;
      drag.lastX = x; drag.lastY = y;
      window.pywebview._jsApiCallback('pywebviewMoveWindow', [Math.round(x), Math.round(y)], 'move');
    };
    const onUp = () => { drag = null; document.documentElement.classList.remove('win-dragging'); };
    bar.addEventListener('mousedown', (e) => {
      if (e.button !== 0 || e.target.closest('button, a, input')) return;
      if (windowBusy() || !window.pywebview._jsApiCallback) return;
      drag = { offX: e.clientX, offY: e.clientY, lastX: e.screenX, lastY: e.screenY };
      document.documentElement.classList.add('win-dragging');
      e.preventDefault();
    });
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
    bar.addEventListener('dblclick', (e) => {
      if (e.target.closest('button, a, input')) return;
      ui.actions['win-maximize'] && ui.actions['win-maximize'].call(ui, bar, e);
    });
    window.addEventListener('tishora:window', (e) => { if (e.detail) setMaximized(!!e.detail.maximized); });
  })();

  ui.prototypeClose = null;
  ui.closeSidebar = function () { const a = $('#app'); if (a) a.classList.remove('sidebar-open'); };
  ui.toggleFullscreen = function () {
    try {
      if (document.fullscreenElement) document.exitFullscreen();
      else document.documentElement.requestFullscreen().catch(() => NP.toast('Полноэкранный режим недоступен в этом окне', { type: 'info' }));
    } catch (e) { NP.toast('Полноэкранный режим недоступен в этом окне', { type: 'info' }); }
  };
  document.addEventListener('fullscreenchange', () => {
    const app = $('#app'); if (app) app.classList.toggle('fullscreen', !!document.fullscreenElement);
  });
})();
