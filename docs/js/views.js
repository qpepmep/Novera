/* Novera views: home, search, library, liked, local, recent, playlist, album, artist, genre, integrations */
(function () {
  'use strict';
  const NP = window.NP;
  const ui = NP.ui;
  const U = NP.utils, $ = U.$, esc = U.esc, icon = NP.icon;

  const SUGGESTIONS = ['Aurora', 'Neon', 'Sakura', 'Lo-Fi', 'Deep Space', 'Golden Hour', 'Rain', 'Static', 'Glass'];
  const GENRE_COLORS = {
    'Ambient': ['#0d9488', '#1e3a8a'], 'Synthwave': ['#db2777', '#4c1d95'], 'Lo-Fi': ['#0369a1', '#312e81'],
    'Chillhop': ['#be185d', '#7c2d12'], 'Deep House': ['#4338ca', '#0e7490'], 'Indie': ['#b45309', '#9f1239'],
    'Dream Pop': ['#0d9488', '#6d28d9'], 'IDM': ['#0891b2', '#86198f'],
  };

  function providerName(id) { return (NP.PROVIDERS_META[id] || {}).name || id; }

  function allArtists() {
    const map = new Map();
    NP.allTracks().forEach((t) => {
      if (!t.artist || t.provider === 'local') return;
      if (!map.has(t.artist)) map.set(t.artist, { name: t.artist, tracks: [], cover: NP.coverFor(t), colors: t.colors, plays: 0 });
      const a = map.get(t.artist);
      a.tracks.push(t);
      a.plays += (t.plays || 0);
    });
    return Array.from(map.values());
  }
  function allPlaylists() {
    const out = [];
    (NP.player.state.userPlaylists || []).forEach((p) => out.push(p));
    (NP.CURATED_PLAYLISTS || []).forEach((p) => out.push(p));
    ['spotify', 'yandex', 'soundcloud'].forEach((id) => { (NP.providers.playlists(id) || []).forEach((p) => out.push(p)); });
    return out;
  }
  function remember(list) {
    (list || []).forEach((t) => { if (t && t.id && !NP.liveTracks.some((x) => x.id === t.id)) NP.liveTracks.push(t); });
  }
  function skeletonRows(n) {
    let s = '<div class="skel-list">';
    for (let i = 0; i < n; i++) s += '<div class="skel-row"><i></i><span></span><em></em></div>';
    return s + '</div>';
  }

  /* ------------------------------------------------------------- cards */
  function playlistCard(pl) {
    const tracks = NP.getTracks(pl.trackIds || []);
    const sub = tracks.length ? ui.tracksWord(tracks.length) : (pl.description || 'Пустой плейлист');
    const tag = pl.tag || (pl.provider ? ui.providerShort(pl.provider) : (pl.custom ? 'Мой плейлист' : 'Плейлист'));
    return `<a class="card reveal" href="#/playlist/${encodeURIComponent(pl.id)}">
      <div class="card-art">
        ${ui.mosaic(tracks, pl.colors)}
        <span class="card-tag">${esc(tag)}</span>
        <button class="card-play" data-action="play-playlist" data-id="${esc(pl.id)}" aria-label="Слушать ${esc(pl.title)}">${icon('play')}</button>
      </div>
      <div class="card-title">${esc(pl.title)}</div>
      <div class="card-sub">${esc(sub)}</div>
    </a>`;
  }
  function albumCard(al) {
    const c1 = (al.colors && al.colors[0]) || '#3ef0c2', c2 = (al.colors && al.colors[1]) || '#8b5cf6';
    return `<a class="card reveal" href="#/album/${encodeURIComponent(al.id)}">
      <div class="card-art">
        <div class="mosaic single" style="--m-c1:${c1};--m-c2:${c2}"><img src="${esc(al.cover)}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/covers/aurora.svg'"></div>
        <span class="card-tag">${esc(al.year || 'Альбом')}</span>
        <button class="card-play" data-action="play-album" data-id="${esc(al.id)}" aria-label="Слушать ${esc(al.title)}">${icon('play')}</button>
      </div>
      <div class="card-title">${esc(al.title)}</div>
      <div class="card-sub">${esc(al.artist)} · ${esc(al.genre || '')}</div>
    </a>`;
  }
  function artistCard(a) {
    return `<a class="card artist-card reveal" href="#/artist/${encodeURIComponent(a.name)}">
      <div class="card-art round">
        <div class="mosaic single round"><img src="${esc(a.cover)}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/covers/aurora.svg'"></div>
        <button class="card-play" data-action="play-artist" data-name="${esc(a.name)}" aria-label="Слушать ${esc(a.name)}">${icon('play')}</button>
      </div>
      <div class="card-title">${esc(a.name)}</div>
      <div class="card-sub">${ui.tracksWord(a.tracks.length)} · ${U.fmtCount(a.plays)} прослушиваний</div>
    </a>`;
  }
  function tileCard(t, listName) {
    return `<button class="tile reveal" data-action="play-from-list" data-list="${listName}" data-track-id="${esc(t.id)}" title="Играть ${esc(t.title)}">
      <div class="tile-art"><img src="${esc(NP.coverFor(t))}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/covers/aurora.svg'"><span class="tile-play">${icon('play')}</span></div>
      <div class="tile-title">${esc(t.title)}</div>
      <div class="tile-sub">${esc(t.artist)}</div>
    </button>`;
  }
  function genreChips() {
    return NP.GENRES.filter((g) => g !== 'Все').map((g) => `<a class="chip lg" href="#/genre/${encodeURIComponent(g)}">${esc(g)}</a>`).join('');
  }
  function genreTile(g) {
    const c = GENRE_COLORS[g] || ['#0ea5e9', '#6d28d9'];
    return `<a class="genre-tile reveal" href="#/genre/${encodeURIComponent(g)}" style="--g1:${c[0]};--g2:${c[1]}"><span class="genre-orb"></span><b>${esc(g)}</b>${icon('arrow-up-right')}</a>`;
  }

  /* ------------------------------------------------------------- HOME */
  ui.viewHome = function () {
    const recent = NP.recentTracks().slice(0, 10);
    const pls = NP.CURATED_PLAYLISTS || [];
    const userPls = NP.player.state.userPlaylists || [];
    const albums = NP.getAlbums();
    const top = NP.TRACKS.slice().sort((a, b) => (b.plays || 0) - (a.plays || 0)).slice(0, 6);
    const cur = NP.player.current();
    const dateStr = new Date().toLocaleDateString('ru-RU', { weekday: 'long', day: 'numeric', month: 'long' });
    const heroCover = cur ? NP.coverFor(cur) : 'assets/covers/aurora.svg';
    const topList = this.trackList(top, { key: 'home:top', context: { type: 'home', id: 'top', name: 'Популярное в Novera' } });
    return `
    <section class="hero reveal">
      <div class="hero-copy">
        <div class="hero-eyebrow"><span class="hero-pulse"></span>${esc(U.greeting())} · ${esc(dateStr)}</div>
        <h1 class="hero-title">Музыка, которая <em>дышит</em> вместе с тобой</h1>
        <p class="hero-sub">Восемь авторских треков, восемь анимированных тем и твои сервисы — Spotify, Яндекс Музыка и SoundCloud — в одном премиальном плеере.</p>
        <div class="hero-actions">
          <button class="btn primary lg" data-action="play-playlist" data-id="for-you">${icon('play')}Слушать подборку</button>
          <button class="btn glass lg" data-action="shuffle-demo">${icon('shuffle')}Смешать всё</button>
          <a class="btn ghost lg" href="#/integrations">${icon('plug')}Подключить сервисы</a>
        </div>
        <div class="hero-stats">
          <div><b>${NP.TRACKS.length}</b><span>треков</span></div>
          <div><b>${NP.THEMES.length}</b><span>тем</span></div>
          <div><b>3</b><span>сервиса</span></div>
          <div><b>8</b><span>EQ-пресетов</span></div>
        </div>
      </div>
      <div class="hero-visual" aria-hidden="true">
        <div class="hero-orb orb-1"></div><div class="hero-orb orb-2"></div><div class="hero-orb orb-3"></div>
        <div class="hero-disc"><div class="hero-disc-ring"></div><img id="hero-disc-cover" src="${esc(heroCover)}" alt=""></div>
        <div class="hero-card hc-1"><img src="assets/covers/neon.svg" alt=""><div><b>Neon Highway</b><span>Kassette Dreams</span></div></div>
        <div class="hero-card hc-2"><img src="assets/covers/space.svg" alt=""><div><b>Deep Space</b><span>Orbital Echo</span></div></div>
        <div class="hero-card hc-3"><img src="assets/covers/golden.svg" alt=""><div><b>Golden Hour</b><span>June &amp; The Pines</span></div></div>
      </div>
    </section>
    ${recent.length ? `<section class="section reveal"><div class="section-head"><div><h2>Продолжить</h2><p>Вы недавно слушали</p></div><a class="link-more" href="#/recent">История ${icon('chevron-right')}</a></div><div class="tile-row">${recent.map((t) => tileCard(t, 'recent')).join('')}</div></section>` : ''}
    <section class="section reveal">
      <div class="section-head"><div><h2>Плейлисты для тебя</h2><p>От ночного драйва до глубокого фокуса — выбери настроение</p></div><a class="link-more" href="#/library">Все плейлисты ${icon('chevron-right')}</a></div>
      <div class="card-grid">${userPls.concat(pls).map(playlistCard).join('')}</div>
    </section>
    <section class="section reveal">
      <div class="section-head"><div><h2>Новые релизы</h2><p>Восемь историй — восемь настроений</p></div></div>
      <div class="card-grid">${albums.map(albumCard).join('')}</div>
    </section>
    <div class="duo">
      <section class="section reveal duo-main">
        <div class="section-head"><div><h2>Популярное в Novera</h2><p>Чаще всего слушают сейчас</p></div></div>
        ${topList}
      </section>
      <aside class="duo-side">
        <div class="side-panel reveal">
          <h3>${icon('plug')}Твои сервисы рядом</h3>
          <p>Подключи Spotify, Яндекс Музыку или SoundCloud — импортируй плейлисты и лайки в Novera.</p>
          <div class="svc-logos"><span class="svc-logo src-spotify">Spotify</span><span class="svc-logo src-yandex">Яндекс Музыка</span><span class="svc-logo src-soundcloud">SoundCloud</span></div>
          <a class="btn primary block" href="#/integrations">${icon('plug')}Настроить интеграции</a>
        </div>
        <div class="side-panel reveal">
          <h3>${icon('palette')}Студия тем</h3>
          <p>Восемь живых фонов: северное сияние, неоновая сетка, сакура, матрица и другие. Переключай на лету.</p>
          <div class="theme-dots-row">${NP.THEMES.map((t) => `<button class="theme-dot-btn" data-action="set-theme" data-theme-id="${t.id}" title="${esc(t.name)} — ${esc(t.ru)}" style="--c1:${t.colors[0]};--c2:${t.colors[1]}"><i></i></button>`).join('')}</div>
          <button class="btn glass block" data-action="open-theme-studio">${icon('sparkles')}Открыть студию</button>
        </div>
      </aside>
    </div>
    <section class="section reveal">
      <div class="section-head"><div><h2>Жанры</h2><p>Быстрый переход к любимому звучанию</p></div></div>
      <div class="chip-row">${genreChips()}</div>
    </section>`;
  };

  /* ------------------------------------------------------------- SEARCH */
  ui.viewSearch = function () {
    const q = (this.searchQuery || '').trim();
    if (q && (!this.searchState || this.searchState.q !== q)) this.prepareSearch(q);
    return `<section class="page-head search-head reveal">
        <div class="search-big">
          <span class="search-big-ico">${icon('search')}</span>
          <input id="search-input" type="search" placeholder="Треки, артисты, альбомы, жанры…" value="${esc(this.searchQuery || '')}" autocomplete="off" spellcheck="false" aria-label="Поиск по каталогу">
          <button class="icon-btn sm" id="search-clear" data-action="search-clear" aria-label="Очистить" ${(this.searchQuery || '') ? '' : 'hidden'}>${icon('x')}</button>
        </div>
      </section>
      <div id="search-body">${q ? this.searchResultsHTML() : this.searchOverviewHTML()}</div>`;
  };
  ui.prepareSearch = function (q) {
    const connected = ['spotify', 'yandex', 'soundcloud'].filter((id) => NP.providers.state[id] && NP.providers.state[id].connected);
    this.searchState = { q: q || '', loading: !!(q && connected.length), remote: {} };
  };
  ui.setSearch = function (q) {
    this.searchQuery = q || '';
    const top = $('#top-search-input');
    if (top && top.value !== this.searchQuery && document.activeElement !== top) top.value = this.searchQuery;
    if (this.route.name !== 'search') { this.nav('#/search'); return; }
    const input = $('#search-input');
    if (input && input.value !== this.searchQuery) input.value = this.searchQuery;
    const clear = $('#search-clear'); if (clear) clear.hidden = !this.searchQuery.trim();
    const qq = this.searchQuery.trim();
    if (qq) { if (!this.searchState || this.searchState.q !== qq) this.prepareSearch(qq); }
    else { clearTimeout(this._searchTimer); this._searchSeq = (this._searchSeq || 0) + 1; }
    this.refreshSearchBody();
    if (qq) this.startSearch(qq);
  };
  ui.refreshSearchBody = function () {
    const body = $('#search-body');
    if (!body) return;
    const q = (this.searchQuery || '').trim();
    body.innerHTML = q ? this.searchResultsHTML() : this.searchOverviewHTML();
  };
  ui.startSearch = function (q) {
    clearTimeout(this._searchTimer);
    const token = ++this._searchSeq;
    if (!q) return;
    if (this.searchState && this.searchState.q !== q) this.prepareSearch(q);
    const connected = ['spotify', 'yandex', 'soundcloud'].filter((id) => NP.providers.state[id] && NP.providers.state[id].connected);
    if (!connected.length) return;
    if (this.searchState.remote && Object.keys(this.searchState.remote).length) return;
    this._searchTimer = setTimeout(async () => {
      let res;
      try { res = await NP.providers.search(q, connected); }
      catch (e) { res = {}; connected.forEach((id) => { res[id] = []; res[id + ':error'] = (e && e.message) || 'Ошибка сети'; }); }
      if (token !== this._searchSeq) return;
      if (this.route.name !== 'search' || (this.searchQuery || '').trim() !== q) return;
      ['spotify', 'yandex', 'soundcloud'].forEach((id) => remember((res || {})[id]));
      this.searchState.loading = false;
      this.searchState.remote = res || {};
      this.refreshSearchBody();
    }, 260);
  };
  ui.localSearch = function (q) {
    const s = q.toLowerCase();
    const hit = (t) => (t.title + ' ' + t.artist + ' ' + (t.album || '') + ' ' + (t.genre || '')).toLowerCase().indexOf(s) >= 0;
    return {
      tracks: NP.TRACKS.filter(hit),
      playlists: allPlaylists().filter((p) => ((p.title || '') + ' ' + (p.description || '')).toLowerCase().indexOf(s) >= 0),
      albums: NP.getAlbums().filter((a) => (a.title + ' ' + a.artist + ' ' + (a.genre || '')).toLowerCase().indexOf(s) >= 0),
      artists: allArtists().filter((a) => a.name.toLowerCase().indexOf(s) >= 0),
    };
  };
  ui.searchOverviewHTML = function () {
    const key = this.reg('search:all', NP.TRACKS, { type: 'search', id: 'all', name: 'Все треки Novera' });
    return `<section class="section reveal">
        <div class="section-head"><div><h2>Обзор жанров</h2><p>Найди своё звучание</p></div></div>
        <div class="genre-grid">${NP.GENRES.filter((g) => g !== 'Все').map(genreTile).join('')}</div>
      </section>
      <section class="section reveal">
        <div class="section-head"><div><h2>Популярные запросы</h2></div></div>
        <div class="chip-row">${SUGGESTIONS.map((s) => `<button class="chip lg" data-action="search-suggest" data-q="${esc(s)}">${icon('search')}${esc(s)}</button>`).join('')}</div>
      </section>
      <section class="section reveal">
        <div class="section-head"><div><h2>Все треки Novera</h2><p>${ui.tracksWord(NP.TRACKS.length)} · демо-каталог доступен офлайн</p></div></div>
        ${this.trackListHTML(key, NP.TRACKS, {})}
      </section>`;
  };
  ui.searchSection = function (title, body) {
    return `<section class="section reveal"><div class="section-head sm"><div><h2 class="h3">${title}</h2></div></div>${body}</section>`;
  };
  ui.searchResultsHTML = function () {
    const st = this.searchState || { q: (this.searchQuery || '').trim(), loading: false, remote: {} };
    const q = st.q || (this.searchQuery || '').trim();
    if (!q) return this.searchOverviewHTML();
    const local = this.localSearch(q);
    const parts = [];
    if (local.playlists.length) parts.push(this.searchSection('Плейлисты', `<div class="card-grid">${local.playlists.slice(0, 8).map(playlistCard).join('')}</div>`));
    if (local.artists.length) parts.push(this.searchSection('Исполнители', `<div class="card-grid">${local.artists.map(artistCard).join('')}</div>`));
    if (local.albums.length) parts.push(this.searchSection('Альбомы', `<div class="card-grid">${local.albums.map(albumCard).join('')}</div>`));
    if (local.tracks.length) {
      const key = this.reg('search:demo', local.tracks, { type: 'search', id: 'demo', name: 'Поиск · Novera Local' });
      parts.push(this.searchSection(`Треки <span class="cnt">Novera Local · ${local.tracks.length}</span>`, this.trackListHTML(key, local.tracks, {})));
    }
    const remote = st.remote || {};
    ['spotify', 'yandex', 'soundcloud'].forEach((id) => {
      const info = NP.providers.state[id];
      if (!info || !info.connected) return;
      const meta = NP.PROVIDERS_META[id];
      const chip = `<span class="src-chip src-${id}"><i></i>${esc(meta.short)}</span>`;
      const err = remote[id + 'Error'] || remote[id + ':error'];
      const list = remote[id];
      const title = `Треки <span class="cnt">${esc(meta.name)}</span> ${chip}`;
      if (st.loading && !Array.isArray(list) && !err) { parts.push(this.searchSection(title, skeletonRows(4))); return; }
      if (err) {
        parts.push(this.searchSection(title, `<div class="inline-note warn">${icon('alert')}<span>${esc(err)}</span><button class="btn xs ghost" data-action="retry-search">${icon('refresh')}Повторить</button></div>`));
        return;
      }
      if (Array.isArray(list) && list.length) {
        const key = this.reg('search:' + id, list, { type: 'search', id, name: 'Поиск · ' + meta.name });
        parts.push(this.searchSection(`Треки <span class="cnt">${esc(meta.name)} · ${list.length}</span> ${chip}`, this.trackListHTML(key, list, {})));
      } else if (Array.isArray(list)) {
        parts.push(this.searchSection(title, `<div class="inline-note">${icon('info')}<span>В ${esc(meta.name)} по запросу «${esc(q)}» ничего не нашлось.</span></div>`));
      }
    });
    if (!parts.length) {
      parts.push(this.emptyState('search', 'Ничего не найдено', 'Проверьте написание или попробуйте другой запрос — например, «Aurora» или «Neon».', `<a class="btn glass" href="#/integrations">${icon('plug')}Подключить сервисы</a>`));
    }
    return `<div class="search-results-inner">${parts.join('')}</div>`;
  };
  ui.action('search-clear', function () {
    this.setSearch('');
    const si = $('#search-input');
    if (si) si.focus(); else { const t = $('#top-search-input'); if (t) t.focus(); }
  });
  ui.action('search-suggest', function (el) {
    this.setSearch(el.dataset.q);
    const si = $('#search-input');
    if (si) { si.focus(); try { si.setSelectionRange(si.value.length, si.value.length); } catch (e) {} }
  });
  ui.action('retry-search', function () {
    const q = (this.searchQuery || '').trim();
    if (!q) return;
    this.prepareSearch(q);
    this.refreshSearchBody();
    this.startSearch(q);
  });

  /* ------------------------------------------------------------- LIBRARY */
  ui.viewLibrary = function () {
    const tab = this.libTab || 'playlists';
    const tabs = [['playlists', 'Плейлисты', 'list-music'], ['albums', 'Альбомы', 'disc'], ['artists', 'Исполнители', 'mic'], ['tracks', 'Треки', 'music']];
    const pls = allPlaylists();
    const albums = NP.getAlbums();
    const artists = allArtists();
    const all = NP.allTracks();
    let body = '';
    if (tab === 'playlists') {
      body = `<div class="card-grid"><button class="card create-card reveal" data-action="new-playlist"><div class="card-art create-art">${icon('plus')}</div><div class="card-title">Новый плейлист</div><div class="card-sub">Собери свою подборку</div></button>${pls.map(playlistCard).join('')}</div>`;
    } else if (tab === 'albums') {
      body = `<div class="card-grid">${albums.map(albumCard).join('')}</div>`;
    } else if (tab === 'artists') {
      body = `<div class="card-grid">${artists.map(artistCard).join('')}</div>`;
    } else {
      const key = this.reg('library:all', all, { type: 'library', id: 'all', name: 'Библиотека' });
      body = all.length
        ? `<div class="section-head sm"><div><p class="muted">${ui.tracksWord(all.length)} · ${ui.durationText(NP.totalDuration(all))}</p></div><button class="btn sm glass" data-action="play-all-library">${icon('play')}Слушать всё</button></div>${this.trackListHTML(key, all, {})}`
        : this.emptyState('library', 'Библиотека пуста', 'Подключите сервисы или добавьте локальные файлы.');
    }
    return `<section class="page-head reveal"><div><div class="eyebrow">Коллекция</div><h1 class="page-title">Библиотека</h1><p class="page-sub">Плейлисты, альбомы и исполнители — всё в одном месте</p></div></section>
      <div class="seg reveal" role="tablist">${tabs.map((t) => `<button class="seg-btn ${tab === t[0] ? 'active' : ''}" data-action="lib-tab" data-tab="${t[0]}">${icon(t[2])}<span>${t[1]}</span></button>`).join('')}</div>
      <div class="library-body">${body}</div>`;
  };
  ui.action('lib-tab', function (el) { this.libTab = el.dataset.tab; this.renderView(); });

  /* ------------------------------------------------------------- LIKED */
  ui.viewLiked = function () {
    const tracks = NP.likedTracks();
    const key = this.reg('liked', tracks, { type: 'liked', id: 'liked', name: 'Мне нравится' });
    return `<section class="page-hero reveal" style="--h1:#f43f5e;--h2:#8b5cf6">
        <div class="ph-art ph-icon">${icon('heart-fill')}</div>
        <div class="ph-copy">
          <div class="ph-type">${icon('heart')}Коллекция</div>
          <h1>Мне нравится</h1>
          <p class="ph-meta">${ui.tracksWord(tracks.length)}${tracks.length ? ' · ' + ui.durationText(NP.totalDuration(tracks)) : ''}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="play-liked" ${tracks.length ? '' : 'disabled'}>${icon('play')}Слушать</button>
            <button class="btn glass lg" data-action="shuffle-liked" ${tracks.length ? '' : 'disabled'}>${icon('shuffle')}Вперемешку</button>
          </div>
        </div>
      </section>
      ${tracks.length ? this.trackListHTML(key, tracks, {}) : this.emptyState('heart', 'Пока пусто', 'Нажимайте на сердечко у треков, которые вам нравятся, — они появятся здесь.', `<a class="btn glass" href="#/home">${icon('home')}На главную</a>`)}`;
  };

  /* ------------------------------------------------------------- LOCAL */
  ui.viewLocal = function () {
    const tracks = NP.localTracks || [];
    const key = this.reg('local', tracks, { type: 'local', id: 'local', name: 'Локальные файлы' });
    return `<section class="page-hero reveal" style="--h1:#38bdf8;--h2:#8b5cf6">
        <div class="ph-art ph-icon">${icon('folder')}</div>
        <div class="ph-copy">
          <div class="ph-type">${icon('headphones')}На этом компьютере</div>
          <h1>Локальные файлы</h1>
          <p class="ph-meta">${ui.tracksWord(tracks.length)}${tracks.length ? ' · ' + ui.durationText(NP.totalDuration(tracks)) : ' · MP3, WAV, FLAC, OGG, M4A'}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="import-files">${icon('upload')}Импортировать файлы</button>
            ${tracks.length ? `<button class="btn glass lg" data-action="play-local">${icon('play')}Слушать всё</button><button class="btn ghost lg danger-text" data-action="clear-local">${icon('trash')}Очистить</button>` : ''}
          </div>
        </div>
      </section>
      ${tracks.length
        ? this.trackListHTML(key, tracks, { localRemove: true })
        : `<div class="dropzone reveal" data-action="import-files"><div class="dropzone-ico">${icon('upload')}</div><h3>Перетащите аудиофайлы сюда</h3><p>или нажмите, чтобы выбрать. Файлы сохраняются в памяти приложения и никуда не отправляются.</p><span class="btn glass">${icon('folder')}Выбрать файлы</span></div>`}
      <p class="fine-print">${icon('info')}Локальные треки доступны только в Novera на этом устройстве. Поддерживаются MP3, WAV, OGG, FLAC, M4A, AAC и OPUS.</p>`;
  };

  /* ------------------------------------------------------------- RECENT */
  ui.viewRecent = function () {
    const hist = NP.player.state.history || [];
    const tracks = NP.recentTracks();
    const key = this.reg('recent', tracks, { type: 'recent', id: 'recent', name: 'Недавно прослушано' });
    const playsWord = ui.plural(hist.length, 'прослушивание', 'прослушивания', 'прослушиваний');
    return `<section class="page-head reveal">
        <div><div class="eyebrow">История</div><h1 class="page-title">Недавно прослушано</h1><p class="page-sub">${ui.tracksWord(tracks.length)} · ${hist.length} ${playsWord}</p></div>
        ${hist.length ? `<button class="btn sm ghost" data-action="clear-history">${icon('trash')}Очистить историю</button>` : ''}
      </section>
      ${tracks.length
        ? `<div class="section-head sm"><div></div><button class="btn sm glass" data-action="play-from-list" data-list="recent" data-track-id="${esc(tracks[0].id)}">${icon('play')}Продолжить</button></div>${this.trackListHTML(key, tracks, {})}`
        : this.emptyState('clock', 'История пуста', 'Треки, которые вы слушаете, появятся здесь.', `<a class="btn glass" href="#/home">${icon('home')}К главной</a>`)}`;
  };
  ui.action('clear-history', function () {
    NP.confirm({
      title: 'Очистить историю?', text: 'Список недавно прослушанных треков будет очищен. Лайки и плейлисты останутся на месте.', confirm: 'Очистить', danger: false,
      onConfirm: () => { NP.player.state.history = []; NP.player.emit('history'); NP.player.persist(); this.renderView(); NP.toast('История очищена', { type: 'info' }); },
    });
  });

  /* ------------------------------------------------------------- PLAYLIST */
  ui.viewPlaylist = function (id) {
    const pl = this.findPlaylist(id);
    if (!pl) return this.viewNotFound('Плейлист не найден');
    const tracks = NP.getTracks(pl.trackIds || []);
    const key = this.reg('playlist', tracks, { type: 'playlist', id: pl.id, name: pl.title });
    const custom = !!pl.custom, isProvider = !!pl.provider;
    const colors = pl.colors || ['#3ef0c2', '#8b5cf6'];
    const typeLabel = isProvider ? ('Плейлист · ' + providerName(pl.provider)) : (custom ? 'Мой плейлист' : 'Плейлист Novera');
    return `<section class="page-hero reveal" style="--h1:${colors[0]};--h2:${colors[1]}">
        <div class="ph-art">${this.mosaic(tracks, colors, 'big')}</div>
        <div class="ph-copy">
          <div class="ph-type">${icon(isProvider ? 'cloud' : (custom ? 'user' : 'sparkles'))}${esc(typeLabel)}</div>
          <h1>${esc(pl.title)}</h1>
          ${pl.description ? `<p class="ph-desc">${esc(pl.description)}</p>` : ''}
          <p class="ph-meta">${ui.tracksWord(tracks.length)}${tracks.length ? ' · ' + durationOf(tracks) : ''}${pl.updatedAt ? ' · обновлён ' + U.timeAgo(pl.updatedAt) : ''}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="play-playlist" data-id="${esc(pl.id)}" ${tracks.length ? '' : 'disabled'}>${icon('play')}Слушать</button>
            <button class="btn glass lg" data-action="shuffle-playlist" data-id="${esc(pl.id)}" ${tracks.length ? '' : 'disabled'}>${icon('shuffle')}Вперемешку</button>
            ${isProvider && pl.externalUrl ? `<a class="btn ghost lg" href="${esc(pl.externalUrl)}" target="_blank" rel="noopener">${icon('external')}Открыть в сервисе</a>` : ''}
            ${custom ? `<button class="icon-btn" data-action="edit-playlist" data-id="${esc(pl.id)}" title="Редактировать плейлист">${icon('edit')}</button><button class="icon-btn danger-hover" data-action="delete-playlist" data-id="${esc(pl.id)}" title="Удалить плейлист">${icon('trash')}</button>` : ''}
          </div>
        </div>
      </section>
      ${tracks.length ? this.trackListHTML(key, tracks, custom ? { playlistId: pl.id } : {}) : this.emptyState('list-music', 'В плейлисте пока нет треков', 'Найдите музыку в поиске или библиотеке и добавьте её через меню «⋯» у трека.', `<a class="btn glass" href="#/search">${icon('search')}Перейти в поиск</a>`)}`;
  };
  function durationOf(tracks) { return ui.durationText(NP.totalDuration(tracks)); }

  /* ------------------------------------------------------------- ALBUM */
  ui.viewAlbum = function (id) {
    const al = NP.getAlbum(id);
    if (!al) return this.viewNotFound('Альбом не найден');
    const tracks = al.tracks;
    const key = this.reg('album', tracks, { type: 'album', id: al.id, name: al.title });
    const colors = al.colors || ['#3ef0c2', '#8b5cf6'];
    return `<section class="page-hero reveal" style="--h1:${colors[0]};--h2:${colors[1]}">
        <div class="ph-art"><div class="ph-cover"><img src="${esc(al.cover)}" alt="" onerror="this.onerror=null;this.src='assets/covers/aurora.svg'"></div></div>
        <div class="ph-copy">
          <div class="ph-type">${icon('disc')}Альбом</div>
          <h1>${esc(al.title)}</h1>
          <p class="ph-meta"><a class="inline-link" href="#/artist/${encodeURIComponent(al.artist)}">${esc(al.artist)}</a>${al.year ? ' · ' + al.year : ''}${al.genre ? ' · ' + esc(al.genre) : ''} · ${ui.tracksWord(tracks.length)}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="play-album" data-id="${esc(al.id)}">${icon('play')}Слушать</button>
            <button class="btn glass lg" data-action="shuffle-album" data-id="${esc(al.id)}">${icon('shuffle')}Вперемешку</button>
          </div>
        </div>
      </section>
      ${this.trackListHTML(key, tracks, {})}`;
  };

  /* ------------------------------------------------------------- ARTIST */
  ui.viewArtist = function (name) {
    const tracks = NP.artistTracks(name);
    if (!tracks.length) return this.viewNotFound('Исполнитель не найден');
    const first = tracks[0];
    const plays = tracks.reduce((s, t) => s + (t.plays || 0), 0);
    const key = this.reg('artist', tracks, { type: 'artist', id: name, name });
    const albums = NP.getAlbums().filter((a) => a.tracks.some((t) => t.artist === name));
    const colors = first.colors || ['#3ef0c2', '#8b5cf6'];
    return `<section class="page-hero artist-hero reveal" style="--h1:${colors[0]};--h2:${colors[1]}">
        <div class="ph-art round"><div class="ph-cover round"><img src="${esc(NP.coverFor(first))}" alt="" onerror="this.onerror=null;this.src='assets/covers/aurora.svg'"></div></div>
        <div class="ph-copy">
          <div class="ph-type">${icon('mic')}Исполнитель</div>
          <h1>${esc(name)}</h1>
          <p class="ph-meta">${ui.tracksWord(tracks.length)} · ${U.fmtCount(plays)} прослушиваний${first.genre ? ' · ' + esc(first.genre) : ''}${first.provider !== 'demo' ? ' · ' + ui.providerChip(first) : ''}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="play-artist" data-name="${esc(name)}">${icon('play')}Слушать</button>
            <button class="btn glass lg" data-action="shuffle-artist" data-name="${esc(name)}">${icon('shuffle')}Вперемешку</button>
          </div>
        </div>
      </section>
      ${this.trackListHTML(key, tracks, {})}
      ${albums.length ? `<section class="section reveal"><div class="section-head"><div><h2>Релизы</h2></div></div><div class="card-grid">${albums.map(albumCard).join('')}</div></section>` : ''}`;
  };

  /* ------------------------------------------------------------- GENRE */
  ui.viewGenre = function (g) {
    const tracks = NP.genreTracks(g);
    const colors = GENRE_COLORS[g] || ['#0ea5e9', '#6d28d9'];
    const key = this.reg('genre', tracks, { type: 'genre', id: g, name: g });
    return `<section class="page-hero reveal" style="--h1:${colors[0]};--h2:${colors[1]}">
        <div class="ph-art ph-icon">${icon('wave')}</div>
        <div class="ph-copy">
          <div class="ph-type">${icon('music')}Жанр</div>
          <h1>${esc(g)}</h1>
          <p class="ph-meta">${ui.tracksWord(tracks.length)}</p>
          <div class="ph-actions">
            <button class="btn primary lg" data-action="play-genre" data-genre="${esc(g)}">${icon('play')}Слушать</button>
            <button class="btn glass lg" data-action="shuffle-genre" data-genre="${esc(g)}">${icon('shuffle')}Вперемешку</button>
          </div>
        </div>
      </section>
      ${tracks.length ? this.trackListHTML(key, tracks, {}) : this.emptyState('music', 'Пока нет треков', 'В этом жанре ещё нет композиций.')}`;
  };

  ui.viewNotFound = function (msg) {
    return `<div class="notfound">${this.emptyState('alert', msg || 'Страница не найдена', 'Возможно, ссылка устарела или объект был удалён.', `<a class="btn primary" href="#/home">${icon('home')}На главную</a>`)}</div>`;
  };

  /* ------------------------------------------------------------- INTEGRATIONS */
  ui.viewIntegrations = function () {
    return `<section class="page-head reveal">
        <div><div class="eyebrow">Экосистема</div><h1 class="page-title">Сервисы и интеграции</h1><p class="page-sub">Подключите любимые сервисы — Novera импортирует плейлисты, лайки и метаданные. Демо-каталог работает всегда.</p></div>
      </section>
      <div class="prov-grid">${['demo', 'spotify', 'yandex', 'soundcloud'].map((id) => this.providerCard(id)).join('')}</div>
      <div class="fine-print-block reveal">${icon('info')}<p>Токены и ключи хранятся только в локальном хранилище Novera на этом компьютере. Плеер не отправляет их третьим лицам, кроме API самих сервисов. Демо-треки синтезированы специально для Novera.</p></div>`;
  };
  ui.providerCard = function (id) {
    const m = NP.PROVIDERS_META[id];
    const st = NP.providers.state[id] || {};
    const status = NP.providers.status(id);
    const cfg = (NP.providers.cfg && NP.providers.cfg[id]) || {};
    const isDemo = id === 'demo';
    const connected = !!status.connected;
    const imported = st.imported || null;
    const syncDate = st.lastSync ? U.timeAgo(st.lastSync) : '—';
    const user = st.user || (imported && imported.user);
    const redirect = (location.origin && location.origin !== 'null') ? NP.providers.redirectUri() : '';
    let formHTML = '';
    if (id === 'yandex') {
      const defId = (NP.providers.yandexClientId && NP.providers.yandexClientId()) || '';
      formHTML = `<div class="prov-form prov-form-yandex">
        <div class="oauth-head">
          <span class="oauth-ico">${icon('user')}</span>
          <div><b>Вход через Яндекс ID</b><small>${defId && !cfg.clientId ? 'Используется встроенный Client ID — просто нажмите «Войти через Яндекс».' : 'Укажите Client ID приложения с oauth.yandex.ru — токен будет получен автоматически.'}</small></div>
        </div>
        <label class="field"><span class="field-label">Client ID приложения Яндекс OAuth <em>не секрет</em></span><input type="text" data-provider-field="clientId" data-provider="yandex" value="${esc(cfg.clientId || defId || '')}" placeholder="Например, 1a2b3c4d5e6f…" autocomplete="off" spellcheck="false"><small class="field-hint">Свойства приложения на oauth.yandex.ru → ClientID. Client Secret не нужен: используется PKCE.</small></label>
        ${redirect ? `<div class="field readonly"><span class="field-label">Redirect URI для OAuth</span><div class="copy-row"><code>${esc(redirect)}</code><button class="btn xs ghost" data-action="copy-text" data-copy="${esc(redirect)}" type="button">${icon('link')}Копировать</button></div><small class="field-hint">Добавьте адрес в приложении: Платформы → Веб-сервисы → Redirect URI. Для exe и для сайта адреса разные — добавьте оба.</small></div>` : ''}
        <details class="prov-advanced">
          <summary>${icon('key')}<span>Ручной токен и прокси</span><small>запасной вариант</small></summary>
          <div class="prov-advanced-body">
            <label class="field"><span class="field-label">OAuth-токен (вручную)</span><input type="password" data-provider-field="token" data-provider="yandex" value="${esc(cfg.token || '')}" placeholder="y0_Ag…" autocomplete="off" spellcheck="false"><small class="field-hint">Если вход через Яндекс недоступен. Хранится только на этом устройстве.</small></label>
            <label class="field"><span class="field-label">CORS-прокси</span><input type="text" data-provider-field="proxy" data-provider="yandex" value="${esc(cfg.proxy || '')}" placeholder="https://novera-proxy.ваш-ник.workers.dev/" autocomplete="off" spellcheck="false"><small class="field-hint">Нужен только на сайте (github.io) для запросов к api.music.yandex.net. В приложении Novera запросы уже идут через встроенный локальный прокси — поле можно не заполнять. Подойдёт Cloudflare Worker из папки server/.</small></label>
            <button class="btn ghost sm" data-action="connect-yandex-token" data-provider="yandex" type="button">${icon('plug')}Подключить по токену</button>
          </div>
        </details>
      </div>`;
    } else if (!isDemo) {
      formHTML = `<div class="prov-form">
        ${(m.auth || []).map((f) => `<label class="field"><span class="field-label">${esc(f.label)}</span><input type="${f.type}" data-provider-field="${esc(f.key)}" data-provider="${id}" value="${esc(cfg[f.key] || '')}" placeholder="${esc(f.placeholder || '')}" autocomplete="off" spellcheck="false"><small class="field-hint">${esc(f.hint || '')}</small></label>`).join('')}
        ${id === 'spotify' && redirect ? `<div class="field readonly"><span class="field-label">Redirect URI для OAuth</span><div class="copy-row"><code>${esc(redirect)}</code><button class="btn xs ghost" data-action="copy-text" data-copy="${esc(redirect)}" type="button">${icon('link')}Копировать</button></div><small class="field-hint">Укажите этот адрес в настройках приложения Spotify. Без OAuth можно вставить access token вручную.</small></div>` : ''}
      </div>`;
    }
    const stats = connected && !isDemo ? `<div class="prov-stats">
        ${user && (user.name || user.login) ? `<div><span>Аккаунт</span><b>${esc(user.name || user.login)}</b></div>` : ''}
        ${imported ? `<div><span>Треков</span><b>${(imported.tracks || []).length}</b></div><div><span>Плейлистов</span><b>${(imported.playlists || []).length}</b></div>` : ''}
        <div><span>Синхронизация</span><b>${esc(syncDate)}</b></div>
      </div>` : '';
    const actions = isDemo ? '' : `<div class="prov-actions">
        ${connected
          ? `<button class="btn primary" data-action="sync-provider" data-provider="${id}">${icon('refresh')}Синхронизировать</button>`
          : (id === 'yandex'
            ? `<button class="btn primary yandex-login-btn" data-action="yandex-login" data-provider="yandex">${icon('login')}Войти через Яндекс</button>`
            : `<button class="btn primary" data-action="connect-provider" data-provider="${id}">${icon('plug')}${id === 'spotify' ? 'Войти и подключить' : 'Подключить'}</button>`)}
        ${connected ? `<button class="btn ghost danger-text" data-action="disconnect-provider" data-provider="${id}">${icon('logout')}Отключить</button>` : ''}
        ${m.link ? `<a class="btn ghost" href="${m.link}" target="_blank" rel="noopener">${icon('external')}${id === 'yandex' ? 'oauth.yandex.ru' : 'Сайт сервиса'}</a>` : ''}
      </div>`;
    return `<article class="prov-card prov-${id} ${connected ? 'connected' : ''} reveal" id="prov-${id}" style="--pc:${m.color};--pbg:${m.bg}">
      <header class="prov-head">
        <div class="prov-logo" style="background:${m.bg}"><span>${esc(m.icon)}</span></div>
        <div class="prov-title"><h2>${esc(m.name)}</h2><span class="prov-tag">${esc(m.tag)}</span></div>
        <span class="prov-status ${status.connected ? (status.error ? 'err' : 'ok') : ''}"><i></i>${esc(status.label)}</span>
      </header>
      <p class="prov-desc">${esc(m.desc)}</p>
      <ul class="prov-features">${(m.features || []).map((f) => `<li>${icon('check')}${esc(f)}</li>`).join('')}</ul>
      ${stats}
      ${connected && status.error ? `<div class="inline-note warn">${icon('alert')}<span>${esc(status.error)}</span></div>` : ''}
      ${formHTML}
      ${actions}
      ${m.steps ? `<details class="prov-steps-box" ${connected ? '' : 'open'}><summary>Как подключить</summary><ol class="prov-steps">${m.steps.map((s) => `<li>${esc(s)}</li>`).join('')}</ol></details>` : ''}
      <p class="prov-note">${icon('info')}<span>${esc(m.note || '')}</span></p>
    </article>`;
  };

  /* ------------------------------------------------------------- PLAY ACTIONS */
  ui.playPlaylist = function (id, shuffle) {
    const pl = this.findPlaylist(id);
    if (!pl) { NP.toast('Плейлист не найден', { type: 'error' }); return; }
    const tracks = NP.getTracks(pl.trackIds || []);
    if (!tracks.length) { NP.toast('В плейлисте пока нет треков', { type: 'info' }); return; }
    const ctx = { type: 'playlist', id: pl.id, name: pl.title };
    if (shuffle) {
      if (!NP.player.state.shuffle) NP.player.toggleShuffle();
      NP.player.playContext(tracks, this.randomInt(tracks.length), ctx);
    } else NP.player.playContext(tracks, 0, ctx);
  };
  ui.playAlbum = function (id, shuffle) {
    const al = NP.getAlbum(id);
    if (!al || !al.tracks.length) return;
    const ctx = { type: 'album', id: al.id, name: al.title };
    if (shuffle) { if (!NP.player.state.shuffle) NP.player.toggleShuffle(); NP.player.playContext(al.tracks, this.randomInt(al.tracks.length), ctx); }
    else NP.player.playContext(al.tracks, 0, ctx);
  };
  ui.playLiked = function (shuffle) {
    const tracks = NP.likedTracks();
    if (!tracks.length) { NP.toast('В «Мне нравится» пока пусто', { type: 'info', sub: 'Отмечайте треки сердечком' }); return; }
    const ctx = { type: 'liked', id: 'liked', name: 'Мне нравится' };
    if (shuffle) { if (!NP.player.state.shuffle) NP.player.toggleShuffle(); NP.player.playContext(tracks, this.randomInt(tracks.length), ctx); }
    else NP.player.playContext(tracks, 0, ctx);
  };
  ui.playArtist = function (name, shuffle) {
    const tracks = NP.artistTracks(name);
    if (!tracks.length) return;
    const ctx = { type: 'artist', id: name, name };
    if (shuffle) { if (!NP.player.state.shuffle) NP.player.toggleShuffle(); NP.player.playContext(tracks, this.randomInt(tracks.length), ctx); }
    else NP.player.playContext(tracks, 0, ctx);
  };
  ui.playGenre = function (g, shuffle) {
    const tracks = NP.genreTracks(g);
    if (!tracks.length) return;
    const ctx = { type: 'genre', id: g, name: g };
    if (shuffle) { if (!NP.player.state.shuffle) NP.player.toggleShuffle(); NP.player.playContext(tracks, this.randomInt(tracks.length), ctx); }
    else NP.player.playContext(tracks, 0, ctx);
  };
  ui.action('play-playlist', function (el) { this.playPlaylist(el.dataset.id, false); });
  ui.action('shuffle-playlist', function (el) { this.playPlaylist(el.dataset.id, true); });
  ui.action('play-album', function (el) { this.playAlbum(el.dataset.id, false); });
  ui.action('shuffle-album', function (el) { this.playAlbum(el.dataset.id, true); });
  ui.action('play-liked', function () { this.playLiked(false); });
  ui.action('shuffle-liked', function () { this.playLiked(true); });
  ui.action('play-artist', function (el) { this.playArtist(el.dataset.name, false); });
  ui.action('shuffle-artist', function (el) { this.playArtist(el.dataset.name, true); });
  ui.action('play-genre', function (el) { this.playGenre(el.dataset.genre, false); });
  ui.action('shuffle-genre', function (el) { this.playGenre(el.dataset.genre, true); });
  ui.action('shuffle-demo', function () {
    const tracks = NP.TRACKS.slice();
    if (!NP.player.state.shuffle) NP.player.toggleShuffle();
    NP.player.playContext(tracks, this.randomInt(tracks.length), { type: 'demo', id: 'all', name: 'Все треки Novera' });
  });
  ui.action('play-all-library', function () {
    const tracks = NP.allTracks();
    if (!tracks.length) return;
    NP.player.playContext(tracks, 0, { type: 'library', id: 'all', name: 'Библиотека' });
  });
  ui.action('play-local', function () {
    const tracks = NP.localTracks || [];
    if (!tracks.length) return;
    NP.player.playContext(tracks, 0, { type: 'local', id: 'local', name: 'Локальные файлы' });
  });
  ui.action('play-from-list', function (el) {
    const name = el.dataset.list, id = el.dataset.trackId;
    let tracks = [], ctx = null;
    if (name === 'recent') { tracks = NP.recentTracks(); ctx = { type: 'recent', id: 'recent', name: 'Недавно прослушано' }; }
    else if (name === 'liked') { tracks = NP.likedTracks(); ctx = { type: 'liked', id: 'liked', name: 'Мне нравится' }; }
    else if (name === 'local') { tracks = NP.localTracks || []; ctx = { type: 'local', id: 'local', name: 'Локальные файлы' }; }
    else { tracks = NP.TRACKS.slice(); ctx = { type: 'demo', id: 'all', name: 'Все треки Novera' }; }
    if (!tracks.length) return;
    const idx = Math.max(0, tracks.findIndex((t) => t.id === id));
    NP.player.playContext(tracks, idx, ctx);
  });
  ui.action('import-files', function () { const fi = $('#file-input'); if (fi) fi.click(); });
  ui.action('remove-local', function (el) { NP.player.removeLocalTrack(el.dataset.trackId); });
  ui.action('clear-local', function () {
    const list = (NP.localTracks || []).slice();
    if (!list.length) return;
    NP.confirm({
      title: 'Очистить локальные файлы?', text: 'Все импортированные аудиофайлы будут удалены с устройства.', confirm: 'Очистить',
      onConfirm: async () => {
        for (const t of list) await NP.player.removeLocalTrack(t.id);
        NP.player.state.queue = NP.player.state.queue.filter((t) => t.provider !== 'local');
        NP.player.emit('queue');
        this.renderView();
        NP.toast('Локальные файлы удалены', { type: 'info' });
      },
    });
  });
  ui.action('remove-from-playlist', function (el) {
    NP.player.removeFromPlaylist(el.dataset.id, el.dataset.trackId);
    NP.toast('Трек убран из плейлиста', { type: 'info', duration: 1800 });
  });
})();
