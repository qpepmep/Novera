/* Tishora views: home, search, library, liked, local, recent, playlist, album, artist, genre, integrations */
(function () {
  'use strict';
  const NP = window.NP;
  const ui = NP.ui;
  const U = NP.utils, $ = U.$, esc = U.esc, icon = NP.icon;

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
    ['spotify', 'yandex', 'vk'].forEach((id) => { (NP.providers.playlists(id) || []).forEach((p) => out.push(p)); });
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
        <div class="mosaic single" style="--m-c1:${c1};--m-c2:${c2}"><img src="${esc(NP.coverFor(al))}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"></div>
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
        <div class="mosaic single round"><img src="${esc(a.cover)}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"></div>
        <button class="card-play" data-action="play-artist" data-name="${esc(a.name)}" aria-label="Слушать ${esc(a.name)}">${icon('play')}</button>
      </div>
      <div class="card-title">${esc(a.name)}</div>
      <div class="card-sub">${ui.tracksWord(a.tracks.length)}${a.plays ? ' · ' + U.fmtCount(a.plays) + ' прослушиваний' : ''}</div>
    </a>`;
  }
  function tileCard(t, listName) {
    return `<button class="tile reveal" data-action="play-from-list" data-list="${listName}" data-track-id="${esc(t.id)}" title="Играть ${esc(t.title)}">
      <div class="tile-art"><img src="${esc(NP.coverFor(t))}" alt="" loading="lazy" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"><span class="tile-play">${icon('play')}</span></div>
      <div class="tile-title">${esc(t.title)}</div>
      <div class="tile-sub">${esc(t.artist)}</div>
    </button>`;
  }

  /* ------------------------------------------------------------- HOME */
  function serviceTile(id) {
    const m = NP.PROVIDERS_META[id], s = NP.providers.status(id);
    const btn = s.connected
      ? `<span class="svc-tile-state on">${icon('check')}Подключён</span>`
      : `<span class="svc-tile-state">${icon('plug')}Подключить</span>`;
    return `<button class="svc-tile reveal" data-action="open-integration" data-provider="${id}" style="--pc:${m.color};--pbg:${m.bg}">
      <span class="svc-tile-logo">${esc(m.icon)}</span>
      <span class="svc-tile-main"><b>${esc(m.name)}</b><small>${esc(m.tag)}</small></span>
      ${btn}
    </button>`;
  }
  ui.viewHome = function () {
    const recent = NP.recentTracks().slice(0, 10);
    const connected = NP.providers.connectedIds();
    const userPls = NP.player.state.userPlaylists || [];
    const providerPls = [];
    ['yandex', 'vk', 'spotify'].forEach((id) => (NP.providers.playlists(id) || []).forEach((p) => providerPls.push(p)));
    const albums = NP.getAlbums();
    const artists = allArtists();
    const all = NP.allTracks();
    const cur = NP.player.current();
    const dateStr = new Date().toLocaleDateString('ru-RU', { weekday: 'long', day: 'numeric', month: 'long' });
    const heroCover = cur ? NP.coverFor(cur) : 'assets/logo.svg?v=4';
    const services = ['yandex', 'vk', 'spotify'];
    const hasContent = recent.length || userPls.length || providerPls.length || albums.length || artists.length;

    let heroActions;
    if (connected.length) {
      heroActions = `<button class="btn primary lg" data-action="play-library-smart">${icon('play')}Слушать музыку</button>
        <a class="btn glass lg" href="#/integrations">${icon('plug')}Сервисы</a>
        <a class="btn ghost lg" href="#/versions">${icon('sparkles')}Что нового</a>`;
    } else {
      heroActions = `<a class="btn primary lg" href="#/integrations">${icon('plug')}Подключить сервис</a>
        <a class="btn glass lg" href="#/versions">${icon('sparkles')}Что нового</a>`;
    }

    const sections = [];
    if (connected.length) {
      sections.push(`<section class="section reveal"><div class="side-panel my-wave-panel" style="background:linear-gradient(120deg,rgba(62,240,194,.18),rgba(139,92,246,.22));border:1px solid rgba(139,92,246,.3);padding:16px;gap:8px;align-items:flex-start">
        <h2 style="display:flex;align-items:center;gap:8px;font-size:20px;line-height:1.3;margin:0"><span style="display:inline-flex;width:24px;height:24px;flex:0 0 24px">${icon('wave').replace('<svg ', '<svg width="24" height="24" style="width:24px;height:24px;flex:none" ')}</span> Моя волна</h2><p>Бесконечное радио по твоему вкусу. Учитывает лайки, историю и пропуски.</p>
        <button class="btn primary" data-action="start-my-wave">${icon('play')} Слушать волну</button>
      </div></section>`);
    }
    if (recent.length) {
      sections.push(`<section class="section reveal"><div class="section-head"><div><h2>Продолжить</h2><p>Вы недавно слушали</p></div><a class="link-more" href="#/recent">История ${icon('chevron-right')}</a></div><div class="tile-row">${recent.map((t) => tileCard(t, 'recent')).join('')}</div></section>`);
    }
    const myPls = userPls.concat(providerPls);
    if (myPls.length) {
      sections.push(`<section class="section reveal"><div class="section-head"><div><h2>${providerPls.length ? 'Плейлисты из сервисов' : 'Мои плейлисты'}</h2><p>${providerPls.length ? 'Импортированы при синхронизации' : 'Собраны вручную'}</p></div><a class="link-more" href="#/library">Все плейлисты ${icon('chevron-right')}</a></div><div class="card-grid">${myPls.slice(0, 12).map(playlistCard).join('')}</div></section>`);
    }
    if (albums.length) {
      sections.push(`<section class="section reveal"><div class="section-head"><div><h2>Альбомы</h2><p>Из вашей библиотеки</p></div></div><div class="card-grid">${albums.slice(0, 8).map(albumCard).join('')}</div></section>`);
    }
    if (artists.length) {
      sections.push(`<section class="section reveal"><div class="section-head"><div><h2>Исполнители</h2><p>Те, кто звучит в вашей библиотеке</p></div></div><div class="card-grid">${artists.slice(0, 8).map(artistCard).join('')}</div></section>`);
    }

    return `
    <section class="hero reveal">
      <div class="hero-copy">
        <div class="hero-eyebrow"><span class="hero-pulse"></span>${esc(U.greeting())} · ${esc(dateStr)}</div>
        <h1 class="hero-title">Твоя музыка. <em>Ничего лишнего.</em></h1>
        <p class="hero-sub">Tishora играет только вашу музыку: из Яндекс Музыки, VK Музыки и Spotify, а ещё локальные файлы с этого компьютера.</p>
        <div class="hero-actions">${heroActions}</div>
        <div class="hero-stats">
          <div><b>${all.length}</b><span>${connected.length ? 'треков в библиотеке' : 'треков'}</span></div>
          <div><b>${connected.length}/${services.length}</b><span>сервисов</span></div>
          <div><b>${NP.THEMES.length}</b><span>тем</span></div>
          <div><b>8</b><span>EQ-пресетов</span></div>
        </div>
      </div>
      <div class="hero-visual" aria-hidden="true">
        <div class="hero-orb orb-1"></div><div class="hero-orb orb-2"></div><div class="hero-orb orb-3"></div>
        <div class="hero-disc"><div class="hero-disc-ring"></div><img id="hero-disc-cover" src="${esc(heroCover)}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"></div>
        ${services.map((id) => { const m = NP.PROVIDERS_META[id]; return `<div class="hero-svc hero-svc-${id}" style="--pc:${m.color};--pbg:${m.bg}"><span>${esc(m.icon)}</span></div>`; }).join('')}
      </div>
    </section>
    ${sections.join('')}
    <section class="section reveal">
      <div class="section-head"><div><h2>${connected.length ? 'Ваши сервисы' : 'С чего начать'}</h2><p>${connected.length ? 'Нажмите на сервис, чтобы открыть настройки' : 'Подключите любой сервис — и плеер откроется'}</p></div></div>
      <div class="svc-tiles">${services.map(serviceTile).join('')}</div>
    </section>
    <div class="duo">
      <section class="section reveal duo-main">
        <div class="side-panel">
          <h3>${icon('folder')}Локальные файлы</h3>
          <p>Добавьте MP3, WAV, FLAC, OGG или M4A с этого компьютера — они останутся в Tishora и никуда не отправятся.</p>
          <a class="btn glass" href="#/local">${icon('upload')}Открыть локальные файлы</a>
        </div>
      </section>
      <aside class="duo-side">
        <div class="side-panel reveal">
          <h3>${icon('palette')}Студия тем</h3>
          <p>Восемь спокойных акцентов и светлая тема. Выберите настроение — интерфейс изменится сразу.</p>
          <div class="theme-dots-row">${NP.THEMES.map((t) => `<button class="theme-dot-btn" data-action="set-theme" data-theme-id="${t.id}" title="${esc(t.name)} — ${esc(t.ru)}" style="--c1:${t.colors[0]};--c2:${t.colors[1]}"><i></i></button>`).join('')}</div>
          <button class="btn glass block" data-action="open-theme-studio">${icon('sparkles')}Открыть студию</button>
        </div>
        <div class="side-panel reveal">
          <h3>${icon('sparkles')}Что нового</h3>
          <p>Версия ${esc(NP.APP_VERSION)}: коротко о том, что изменилось в Tishora.</p>
          <a class="btn ghost block" href="#/versions">${icon('sparkles')}Смотреть изменения</a>
        </div>
      </aside>
    </div>`;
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
    const connected = ['spotify', 'yandex', 'vk'].filter((id) => NP.providers.state[id] && NP.providers.state[id].connected);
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
    const connected = ['spotify', 'yandex', 'vk'].filter((id) => NP.providers.state[id] && NP.providers.state[id].connected);
    if (!connected.length) return;
    if (this.searchState.remote && Object.keys(this.searchState.remote).length) return;
    this._searchTimer = setTimeout(async () => {
      let res;
      try { res = await NP.providers.search(q, connected); }
      catch (e) { res = {}; connected.forEach((id) => { res[id] = []; res[id + ':error'] = (e && e.message) || 'Ошибка сети'; }); }
      if (token !== this._searchSeq) return;
      if (this.route.name !== 'search' || (this.searchQuery || '').trim() !== q) return;
      ['spotify', 'yandex', 'vk'].forEach((id) => remember((res || {})[id]));
      this.searchState.loading = false;
      this.searchState.remote = res || {};
      this.refreshSearchBody();
    }, 260);
  };
  ui.localSearch = function (q) {
    const s = q.toLowerCase();
    const hit = (t) => (t.title + ' ' + t.artist + ' ' + (t.album || '') + ' ' + (t.genre || '')).toLowerCase().indexOf(s) >= 0;
    return {
      tracks: NP.allTracks().filter(hit),
      playlists: allPlaylists().filter((p) => ((p.title || '') + ' ' + (p.description || '')).toLowerCase().indexOf(s) >= 0),
      albums: NP.getAlbums().filter((a) => (a.title + ' ' + a.artist + ' ' + (a.genre || '')).toLowerCase().indexOf(s) >= 0),
      artists: allArtists().filter((a) => a.name.toLowerCase().indexOf(s) >= 0),
    };
  };
  ui.searchOverviewHTML = function () {
    const connected = NP.providers.connectedIds();
    const all = NP.allTracks();
    const key = this.reg('search:all', all, { type: 'search', id: 'all', name: 'Вся библиотека' });
    const pls = allPlaylists();
    const plsBlock = pls.length
      ? `<section class="section reveal"><div class="section-head"><div><h2>Плейлисты</h2></div><a class="link-more" href="#/library">Вся библиотека ${icon('chevron-right')}</a></div><div class="card-grid">${pls.slice(0, 6).map(playlistCard).join('')}</div></section>`
      : '';
    const tracksBlock = all.length
      ? `<section class="section reveal"><div class="section-head"><div><h2>Треки в библиотеке</h2><p>${ui.tracksWord(all.length)} · из подключённых сервисов и локальных файлов</p></div></div>${this.trackListHTML(key, all.slice(0, 12), {})}</section>`
      : `<section class="section reveal">${this.emptyState('search', 'Ищем по вашей музыке', connected.length ? 'Введите название трека, исполнителя или альбома. Поиск идёт по подключённым сервисам и локальным файлам.' : 'Подключите сервис — и здесь появятся ваши треки, плейлисты и исполнители.', `<a class="btn primary" href="#/integrations">${icon('plug')}Подключить сервис</a>`)}</section>`;
    return `${plsBlock}${tracksBlock}`;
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
      const key = this.reg('search:local', local.tracks, { type: 'search', id: 'local', name: 'Поиск по библиотеке' });
      parts.push(this.searchSection(`Треки в библиотеке <span class="cnt">${local.tracks.length}</span>`, this.trackListHTML(key, local.tracks, {})));
    }
    const remote = st.remote || {};
    ['spotify', 'yandex', 'vk'].forEach((id) => {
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
      const anyConnected = NP.providers.hasConnected();
      parts.push(this.emptyState('search', 'Ничего не найдено', anyConnected ? 'Проверьте написание или попробуйте другой запрос. Можно искать по всей вашей библиотеке и в подключённых сервисах.' : 'Чтобы искать музыку, сначала подключите хотя бы один сервис.', anyConnected ? `<a class="btn glass" href="#/library">${icon('library')}Открыть библиотеку</a>` : `<a class="btn primary" href="#/integrations">${icon('plug')}Подключить сервис</a>`));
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
      if (!pls.length) body += this.emptyState('list-music', 'Плейлистов пока нет', 'Создайте свой плейлист или подключите сервис — его плейлисты появятся здесь после синхронизации.', `<a class="btn glass" href="#/integrations">${icon('plug')}Подключить сервис</a>`);
    } else if (tab === 'albums') {
      body = albums.length ? `<div class="card-grid">${albums.map(albumCard).join('')}</div>` : this.emptyState('disc', 'Альбомов пока нет', 'Альбомы появятся, когда в библиотеке будут треки из подключённых сервисов.');
    } else if (tab === 'artists') {
      body = artists.length ? `<div class="card-grid">${artists.map(artistCard).join('')}</div>` : this.emptyState('mic', 'Исполнителей пока нет', 'Исполнители появятся вместе с треками из подключённых сервисов.');
    } else {
      const key = this.reg('library:all', all, { type: 'library', id: 'all', name: 'Библиотека' });
      body = all.length
        ? `<div class="section-head sm"><div><p class="muted">${ui.tracksWord(all.length)} · ${ui.durationText(NP.totalDuration(all))}</p></div><button class="btn sm glass" data-action="play-all-library">${icon('play')}Слушать всё</button></div>${this.trackListHTML(key, all, {})}`
        : this.emptyState('library', 'Библиотека пуста', 'Подключите сервис или добавьте локальные файлы — всё, что вы слушаете, соберётся здесь.', `<a class="btn primary" href="#/integrations">${icon('plug')}Подключить сервис</a>`);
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
      ${tracks.length ? this.trackListHTML(key, tracks, {}) : this.emptyState('heart', 'Пока пусто', 'Нажимайте на сердечко у треков из подключённых сервисов — они появятся здесь.', `<a class="btn glass" href="#/integrations">${icon('plug')}Подключить сервис</a>`)}`;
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
        : `<div class="dropzone reveal" data-action="import-files"><div class="dropzone-ico">${icon('upload')}</div><h3>Перетащите аудиофайлы сюда</h3><p>или нажмите, чтобы выбрать. Файлы сохраняются на этом компьютере и никуда не отправляются.</p><span class="btn glass">${icon('folder')}Выбрать файлы</span></div>`}
      <p class="fine-print">${icon('info')}Локальные треки доступны только в Tishora на этом устройстве: MP3, WAV, OGG, FLAC, M4A, AAC и OPUS.</p>`;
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
    const typeLabel = isProvider ? ('Плейлист · ' + providerName(pl.provider)) : (custom ? 'Мой плейлист' : 'Плейлист');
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
      ${tracks.length ? this.trackListHTML(key, tracks, custom ? { playlistId: pl.id } : {}) : this.emptyState('list-music', 'В плейлисте пока нет треков', 'Найдите музыку в библиотеке или поиске и добавьте её через меню «⋯» у трека.', `<a class="btn glass" href="#/library">${icon('library')}Открыть библиотеку</a>`)}`;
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
        <div class="ph-art"><div class="ph-cover"><img src="${esc(NP.coverFor(al))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"></div></div>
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
        <div class="ph-art round"><div class="ph-cover round"><img src="${esc(NP.coverFor(first))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=4'"></div></div>
        <div class="ph-copy">
          <div class="ph-type">${icon('mic')}Исполнитель</div>
          <h1>${esc(name)}</h1>
          <p class="ph-meta">${ui.tracksWord(tracks.length)} · ${ui.providerChip(first)}</p>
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
    return this.viewNotFound('Жанр недоступен');
  };

  ui.viewNotFound = function (msg) {
    return `<div class="notfound">${this.emptyState('alert', msg || 'Страница не найдена', 'Возможно, ссылка устарела или объект был удалён.', `<a class="btn primary" href="#/home">${icon('home')}На главную</a>`)}</div>`;
  };

  /* ------------------------------------------------------------- INTEGRATIONS */
  ui.viewIntegrations = function () {
    const order = ['yandex', 'vk', 'spotify'];
    const connected = NP.providers.connectedIds();
    const sub = connected.length
      ? `Подключено сервисов: ${connected.length} из ${order.length}. Плеер открыт — можно слушать.`
      : `Подключите хотя бы один из ${order.length} сервисов — после этого откроется плеер.`;
    return `<section class="page-head reveal">
        <div><div class="eyebrow">Экосистема</div><h1 class="page-title">Сервисы</h1><p class="page-sub">${esc(sub)}</p></div>
      </section>
      <div class="prov-grid">${order.map((id) => this.providerCard(id)).join('')}</div>
      <p class="fine-print">${icon('info')}Ключи и токены хранятся только на этом устройстве и передаются лишь самим сервисам.</p>`;
  };
  ui.providerCard = function (id) {
    const m = NP.PROVIDERS_META[id];
    const st = NP.providers.state[id] || {};
    const status = NP.providers.status(id);
    const cfg = (NP.providers.cfg && NP.providers.cfg[id]) || {};
    const connected = !!status.connected;
    const imported = st.imported || null;
    const user = st.user || (imported && imported.user);
    const fld = (f) => `<label class="field"><span class="field-label">${esc(f.label)}</span><input type="${f.type}" data-provider-field="${esc(f.key)}" data-provider="${id}" value="${esc(cfg[f.key] || '')}" placeholder="${esc(f.placeholder || '')}" autocomplete="off" spellcheck="false"></label>`;
    let formHTML = '';
    const authTok = (m.auth || []).find((f) => f.key === 'token') || {};
    const authProxy = (m.auth || []).find((f) => f.key === 'proxy') || {};
    const vkNative = !!(NP.providers.localShell && window.pywebview && window.pywebview.api);
    const proxyField = `<label class="field"><span class="field-label">${esc(authProxy.label || 'CORS-прокси (необязательно)')}</span><input type="text" data-provider-field="proxy" data-provider="${id}" value="${esc(cfg.proxy || '')}" placeholder="${esc(authProxy.placeholder || 'https://your-proxy/?url=')}" autocomplete="off" spellcheck="false"></label>`;
    if (id === 'yandex') {
      formHTML = `<div class="prov-form prov-form-yandex">
        <button class="btn primary yandex-login-btn" data-action="yandex-login" data-provider="yandex" type="button">${icon('login')}${connected ? 'Войти другим аккаунтом' : 'Войти через Яндекс'}</button>
        <details class="prov-advanced">
          <summary>${icon('key')}<span>Ручной токен и прокси</span></summary>
          <div class="prov-advanced-body">
            <label class="field"><span class="field-label">OAuth-токен (вручную)</span><input type="password" data-provider-field="token" data-provider="yandex" value="${esc(cfg.token || '')}" placeholder="y0_Ag…" autocomplete="off" spellcheck="false"></label>
            <label class="field"><span class="field-label">CORS-прокси</span><input type="text" data-provider-field="proxy" data-provider="yandex" value="${esc(cfg.proxy || '')}" placeholder="https://tishora-proxy.ваш-ник.workers.dev/" autocomplete="off" spellcheck="false"></label>
            <button class="btn ghost sm" data-action="connect-yandex-token" data-provider="yandex" type="button">${icon('plug')}Подключить по токену</button>
          </div>
        </details>
      </div>`;
    } else if (id === 'vk' && vkNative) {
      formHTML = `<div class="prov-form prov-form-vk">
        <button class="btn primary vk-login-btn" data-action="vk-login" data-provider="vk" type="button">${icon('login')}${connected ? 'Войти другим аккаунтом' : 'Войти через VK'}</button>
        <div class="prov-hint">${icon('info')}<span>Откроется отдельное окно VK. После входа Tishora сама подключит VK Музыку.</span></div>
        <details class="prov-advanced">
          <summary>${icon('key')}<span>Уже есть токен или ссылка</span></summary>
          <div class="prov-advanced-body">
            <label class="field"><span class="field-label">Токен или ссылка с access_token</span><input type="password" data-provider-field="token" data-provider="vk" value="${esc(cfg.token || '')}" placeholder="vk1.… или https://oauth.vk.ru/blank.html#access_token=…" autocomplete="off" spellcheck="false"></label>
            ${proxyField}
            <button class="btn ghost sm" data-action="connect-provider" data-provider="vk" type="button">${icon('plug')}Подключить вручную</button>
          </div>
        </details>
      </div>`;
    } else if (id === 'vk') {
      formHTML = `<div class="prov-form prov-form-vk">
        <a class="btn primary vk-login-btn" href="${esc(NP.VK_AUTH_URL)}" target="_blank" rel="noopener">${icon('login')}${connected ? 'Войти другим аккаунтом' : 'Войти через VK'}</a>
        <div class="prov-hint">${icon('info')}<span>После входа скопируйте <b>всю ссылку</b> из адресной строки и вставьте её в поле ниже.</span></div>
        <label class="field"><span class="field-label">${esc(authTok.label || 'Ссылка после входа или токен')}</span><input type="password" data-provider-field="token" data-provider="vk" value="${esc(cfg.token || '')}" placeholder="${esc(authTok.placeholder || 'https://oauth.vk.ru/blank.html#access_token=…')}" autocomplete="off" spellcheck="false"></label>
        <details class="prov-advanced">
          <summary>${icon('globe')}<span>CORS-прокси для сайта</span></summary>
          <div class="prov-advanced-body">
            ${proxyField}
            ${authProxy.hint ? `<p class="prov-note">${esc(authProxy.hint)}</p>` : ''}
          </div>
        </details>
      </div>`;
    } else if (id === 'spotify') {
      const redirect = (location.origin && location.origin !== 'null' && location.protocol !== 'file:') ? NP.providers.redirectUri() : '';
      formHTML = `<div class="prov-form prov-form-spotify">
        <button class="btn primary spotify-login-btn" data-action="spotify-login" data-provider="spotify" type="button">${icon('login')}${connected ? 'Войти другим аккаунтом' : 'Войти через Spotify'}</button>
        <div class="prov-hint">${icon('info')}<span>Войдите в аккаунт Spotify в отдельном окне — Tishora сама получит доступ к вашим любимым трекам и плейлистам.</span></div>
        <div class="inline-note warn">${icon('alert')}<span>Spotify разрешает API только владельцу приложения с активной подпиской <b>Spotify Premium</b>; другие аккаунты (до 5) добавьте в <b>User Management</b> приложения.</span></div>
        <label class="field"><span class="field-label">Client ID приложения Spotify</span><input type="text" data-provider-field="clientId" data-provider="spotify" value="${esc(cfg.clientId || '')}" placeholder="Например, 5f1a…" autocomplete="off" spellcheck="false"></label>
        ${redirect ? `<div class="field readonly"><span class="field-label">Redirect URI для Spotify</span><div class="copy-row"><code>${esc(redirect)}</code><button class="btn xs ghost" data-action="copy-text" data-copy="${esc(redirect)}" type="button">${icon('link')}Копировать</button></div></div>` : ''}
        <details class="prov-advanced">
          <summary>${icon('key')}<span>Уже есть access token</span></summary>
          <div class="prov-advanced-body">
            <label class="field"><span class="field-label">${esc(authTok.label || 'Access token (вручную)')}</span><input type="password" data-provider-field="token" data-provider="spotify" value="${esc(cfg.token || '')}" placeholder="${esc(authTok.placeholder || 'Необязательно')}" autocomplete="off" spellcheck="false"></label>
            <button class="btn ghost sm" data-action="connect-provider" data-provider="spotify" type="button">${icon('plug')}Подключить по токену</button>
          </div>
        </details>
      </div>`;
    } else {
      formHTML = `<div class="prov-form">
        ${(m.auth || []).map(fld).join('')}
      </div>`;
    }
    const stats = connected ? `<div class="prov-stats">
        ${user && (user.name || user.login) ? `<div><span>Аккаунт</span><b>${esc(user.name || user.login)}</b></div>` : ''}
        ${imported ? `<div><span>Треков</span><b>${(imported.tracks || []).length}</b></div><div><span>Плейлистов</span><b>${(imported.playlists || []).length}</b></div>` : ''}
        <div><span>Синхронизация</span><b>${esc(st.lastSync ? U.timeAgo(st.lastSync) : '—')}</b></div>
      </div>` : '';
    const connectBtn = (id === 'yandex' || id === 'spotify' || (id === 'vk' && vkNative))
      ? ''
      : `<button class="btn primary" data-action="connect-provider" data-provider="${id}" type="button">${icon('plug')}Подключить</button>`;
    const actions = `<div class="prov-actions">
        ${connected
          ? `<button class="btn primary" data-action="sync-provider" data-provider="${id}" type="button">${icon('refresh')}Синхронизировать</button>`
          : connectBtn}
        ${m.steps ? `<button class="btn glass" data-action="provider-steps" data-provider="${id}" type="button">${icon('info')}Как подключить</button>` : ''}
        ${connected ? `<button class="btn ghost danger-text" data-action="disconnect-provider" data-provider="${id}" type="button">${icon('logout')}Отключить</button>` : ''}
      </div>`;
    return `<article class="prov-card prov-${id} ${connected ? 'connected' : ''} reveal" id="prov-${id}" style="--pc:${m.color};--pbg:${m.bg}">
      <header class="prov-head">
        <div class="prov-logo"><span>${esc(m.icon)}</span></div>
        <div class="prov-title"><h2>${esc(m.name)}</h2><span class="prov-tag">${esc(m.tag)}</span></div>
        <span class="prov-status ${status.connected ? (status.error ? 'err' : 'ok') : ''}"><i></i>${esc(status.label)}</span>
      </header>
      <p class="prov-desc">${esc(m.desc)}</p>
      ${stats}
      ${connected && status.error ? `<div class="inline-note warn">${icon('alert')}<span>${esc(status.error)}</span></div>` : ''}
      ${formHTML}
      ${actions}
    </article>`;
  };
  ui.action('open-integration', function (el) {
    const id = el.dataset.provider;
    if (!id) return;
    this.nav('#/integrations');
    setTimeout(() => {
      const card = document.getElementById('prov-' + id);
      if (card) {
        card.scrollIntoView({ block: 'center', behavior: 'smooth' });
        card.classList.add('prov-flash');
        setTimeout(() => card.classList.remove('prov-flash'), 1100);
      }
    }, 120);
  });
  /* Окно «Как подключить»: короткие шаги + ссылка на сервис. */
  ui.action('provider-steps', function (el) {
    const id = el.dataset.provider;
    const m = NP.PROVIDERS_META[id];
    if (!m) return;
    const inShell = !!(NP.providers && NP.providers.localShell);
    const stepsSrc = (inShell && m.stepsExe) ? m.stepsExe : (m.steps || []);
    const link = inShell && m.linkExe !== undefined ? m.linkExe : m.link;
    const steps = stepsSrc.map((s, i) => `<li><span>${i + 1}</span><p>${esc(s)}</p></li>`).join('');
    const body = `<div class="steps-modal-body">
        <ol class="prov-steps-list">${steps}</ol>
        ${m.note ? `<div class="inline-note">${icon('info')}<span>${esc(m.note)}</span></div>` : ''}
        <div class="steps-modal-links">
          ${link ? `<a class="btn glass sm" href="${esc(link)}" target="_blank" rel="noopener">${icon('external')}${esc(m.linkLabel || 'Открыть сайт')}</a>` : ''}
          <button class="btn primary sm" data-action="provider-close-steps" type="button">${icon('check')}Понятно</button>
        </div>
      </div>`;
    const modal = NP.modal({ eyebrow: m.name, title: 'Как подключить', size: 'sm', className: 'steps-modal', body });
    modal.wrap.addEventListener('click', (e) => {
      if (e.target.closest('[data-action="provider-close-steps"]')) modal.close();
    });
  });

  /* ------------------------------------------------------------- VERSIONS */
  ui.viewVersions = function () {
    const cur = NP.APP_VERSION;
    const list = (NP.CHANGELOG || []).map((rel) => `<section class="release reveal ${rel.current ? 'current' : ''}">
        <header class="release-head">
          <div class="release-ver"><b>${esc(rel.version)}</b>${rel.current ? '<span class="release-badge">Сейчас</span>' : ''}</div>
          <div class="release-title">${esc(rel.title)}</div>
          <div class="release-date">${esc(rel.date)}</div>
        </header>
        ${rel.summary ? `<p class="release-summary">${esc(rel.summary)}</p>` : ''}
        <ul class="release-list">${(rel.changes || []).map((c) => `<li><span class="release-ico">${icon(c.icon || 'check')}</span><span>${esc(c.text)}</span></li>`).join('')}</ul>
      </section>`).join('');
    const inShell = !!NP.providers.localShell;
    return `<section class="page-head reveal">
        <div><div class="eyebrow">Обновления</div><h1 class="page-title">Что нового</h1><p class="page-sub">Сейчас у вас версия ${esc(cur)}. Здесь коротко — что менялось в каждой версии.</p></div>
        <div class="page-head-actions">
          ${inShell ? '' : `<a class="btn primary" href="${esc(NP.DOWNLOAD_URL)}" target="_blank" rel="noopener">${icon('download')}Скачать приложение</a>`}
          <a class="btn glass" href="${esc(NP.RELEASES_URL)}" target="_blank" rel="noopener">${icon('external')}Все выпуски</a>
        </div>
      </section>
      <div class="upd-banner" id="upd-banner" hidden>
        <span class="upd-banner-ico">${icon('download')}</span>
        <div class="upd-banner-main"><b id="upd-banner-title"></b><small id="upd-banner-sub"></small></div>
        <button class="btn sm primary" id="upd-banner-btn" data-action="update-open" type="button">${icon('download')}<span id="upd-banner-btn-text">Обновить</span></button>
      </div>
      <div class="release-list-wrap">${list}</div>
      <p class="fine-print">${icon('info')}Приложение для Windows — версия ${esc(cur)}. Скачать: github.com/qpepmep/Tishora/releases.</p>`;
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
  ui.playGenre = function () {
    NP.toast('Жанровый каталог убран', { type: 'info', sub: 'Ищите музыку по подключённым сервисам' });
  };
  ui.action('play-playlist', function (el) { this.playPlaylist(el.dataset.id, false); });
  ui.action('shuffle-playlist', function (el) { this.playPlaylist(el.dataset.id, true); });
  ui.action('play-album', function (el) { this.playAlbum(el.dataset.id, false); });
  ui.action('shuffle-album', function (el) { this.playAlbum(el.dataset.id, true); });
  ui.action('start-my-wave', function () { NP.myWave.start(); });
  ui.action('play-liked', function () { this.playLiked(false); });
  ui.action('shuffle-liked', function () { this.playLiked(true); });
  ui.action('play-artist', function (el) { this.playArtist(el.dataset.name, false); });
  ui.action('shuffle-artist', function (el) { this.playArtist(el.dataset.name, true); });
  ui.action('play-genre', function (el) { this.playGenre(el.dataset.genre, false); });
  ui.action('shuffle-genre', function (el) { this.playGenre(el.dataset.genre, true); });
  ui.action('shuffle-all', function () {
    const tracks = NP.allTracks();
    if (!tracks.length) return;
    if (!NP.player.state.shuffle) NP.player.toggleShuffle();
    NP.player.playContext(tracks, this.randomInt(tracks.length), { type: 'library', id: 'all', name: 'Вся библиотека' });
  });
  ui.action('play-all-library', function () {
    const tracks = NP.allTracks();
    if (!tracks.length) return;
    NP.player.playContext(tracks, 0, { type: 'library', id: 'all', name: 'Библиотека' });
  });
  ui.action('play-library-smart', function () {
    const tracks = NP.allTracks();
    if (!tracks.length) {
      NP.toast('В библиотеке пока пусто', { type: 'info', sub: 'Подключите сервис или добавьте локальные файлы' });
      this.nav('#/integrations');
      return;
    }
    if (NP.player.state.shuffle) NP.player.playContext(tracks, this.randomInt(tracks.length), { type: 'library', id: 'all', name: 'Библиотека' });
    else NP.player.playContext(tracks, 0, { type: 'library', id: 'all', name: 'Библиотека' });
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
    else { tracks = NP.allTracks(); ctx = { type: 'library', id: 'all', name: 'Библиотека' }; }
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
