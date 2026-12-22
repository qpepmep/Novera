/* Tishora modals, command palette, context menu, provider & playlist actions */
(function () {
  'use strict';
  const NP = window.NP;
  const ui = NP.ui;
  const U = NP.utils, $ = U.$, $$ = U.$$, esc = U.esc, icon = NP.icon;

  const SPEED_OPTS = [0.75, 1, 1.25, 1.5, 1.75, 2];
  const SHORTCUTS = [
    ['Пробел', 'Играть / пауза'], ['← / →', 'Перемотка на 5 секунд'], ['↑ / ↓', 'Громкость ±5%'],
    ['M', 'Выключить звук'], ['L', 'Мне нравится'], ['S', 'Перемешивание'], ['R', 'Режим повтора'],
    ['Q', 'Панель очереди'], ['F', 'Режим «Сейчас играет»'], ['N / P', 'Следующий / предыдущий трек'],
    ['Ctrl + K', 'Командная палитра'], ['Ctrl + F или /', 'Поиск по каталогу'], ['Esc', 'Закрыть окно или панель'],
  ];

  function sleepLabel() {
    const s = NP.player.state.sleep;
    if (!s) return 'Таймер выключен';
    if (s.mode === 'end') return 'Остановка после текущего трека';
    const m = Math.max(0, Math.ceil((s.until - Date.now()) / 60000));
    return 'Осталось примерно ' + m + ' мин';
  }
  function fmtDate(ts) {
    try { return new Date(ts).toLocaleDateString('ru-RU', { day: 'numeric', month: 'short' }); } catch (e) { return ''; }
  }
  function providerName(id) { return (NP.PROVIDERS_META[id] || {}).name || id; }

  /* ================================================================ CONTEXT MENU */
  let menuBound = false;
  ui.openTrackMenu = function (trackId, anchor) {
    const t = NP.getTrack(trackId);
    if (!t) return;
    this.closeMenu();
    const liked = NP.player.isLiked(t.id);
    const albums = NP.getAlbums();
    const album = albums.find((a) => a.tracks.some((x) => x.id === t.id));
    const row = anchor && anchor.closest ? anchor.closest('.track-row') : null;
    const listEl = row ? row.closest('[data-list-key]') : null;
    const listKey = listEl ? listEl.dataset.listKey : '';
    const entry = listKey && this.lists[listKey] ? this.lists[listKey] : null;
    const inQueue = (NP.player.state.queue || []).some((x) => x.id === t.id);
    const items = [];
    items.push({ act: 'play', icon: 'play', label: 'Слушать', sub: entry ? 'в списке «' + (entry.context.name || '') + '»' : '' });
    items.push({ act: 'next', icon: 'next', label: 'Слушать следующим' });
    items.push({ act: 'queue', icon: 'queue', label: inQueue ? 'Уже в очереди' : 'Добавить в очередь' });
    items.push({ act: 'like', icon: liked ? 'heart-fill' : 'heart', label: liked ? 'Убрать из «Мне нравится»' : 'Мне нравится' });
    items.push({ sep: true });
    items.push({ act: 'playlist', icon: 'plus', label: 'Добавить в плейлист…' });
    if (album) items.push({ act: 'album', icon: 'disc', label: 'Перейти к альбому', sub: album.title });
    if (t.artist) items.push({ act: 'artist', icon: 'mic', label: 'Об исполнителе', sub: t.artist });
    if (t.externalUrl) items.push({ act: 'external', icon: 'external', label: 'Открыть в ' + providerName(t.provider) });
    if (t.provider === 'local') { items.push({ sep: true }); items.push({ act: 'remove-local', icon: 'trash', label: 'Удалить из локальных', danger: true }); }
    if (entry && entry.context && entry.context.type === 'playlist') {
      const pl = this.findPlaylist(entry.context.id);
      if (pl && pl.custom) { items.push({ sep: true }); items.push({ act: 'remove-playlist', icon: 'minus', label: 'Убрать из плейлиста', danger: true }); }
    }
    const menu = document.createElement('div');
    menu.className = 'ctx-menu';
    menu.setAttribute('role', 'menu');
    menu.innerHTML = `<div class="ctx-head">
        <img src="${esc(NP.coverFor(t))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=3'">
        <div class="ctx-head-main"><b>${esc(t.title)}</b><span>${esc(t.artist)}</span></div>
        ${t.duration > 0 ? `<span class="ctx-head-dur">${U.fmtTime(t.duration)}</span>` : ''}
      </div>
      <div class="ctx-items">${items.map((it) => it.sep
        ? '<div class="ctx-sep"></div>'
        : `<button class="ctx-item ${it.danger ? 'danger' : ''}" role="menuitem" data-menu-act="${it.act}">${icon(it.icon)}<span class="ctx-item-label">${esc(it.label)}${it.sub ? `<small>${esc(it.sub)}</small>` : ''}</span></button>`).join('')}</div>`;
    menu.addEventListener('click', (e) => {
      const b = e.target.closest('[data-menu-act]');
      if (!b) return;
      e.preventDefault(); e.stopPropagation();
      const act = b.dataset.menuAct;
      this.closeMenu();
      this.menuAct(act, t, entry, anchor);
    });
    const root = $('#menu-root');
    root.appendChild(menu);
    const r = anchor && anchor.getBoundingClientRect ? anchor.getBoundingClientRect() : { left: window.innerWidth / 2, right: window.innerWidth / 2, top: 100, bottom: 100 };
    const w = menu.offsetWidth, h = menu.offsetHeight;
    let left = Math.min(r.right - w, window.innerWidth - w - 12);
    left = Math.max(12, left);
    let top = r.bottom + 8;
    if (top + h > window.innerHeight - 12) top = Math.max(12, r.top - h - 8);
    if (top + h > window.innerHeight - 12) top = Math.max(12, window.innerHeight - h - 12);
    menu.style.left = left + 'px';
    menu.style.top = top + 'px';
    requestAnimationFrame(() => menu.classList.add('open'));
    this.openMenuEl = menu;
    if (!menuBound) {
      menuBound = true;
      document.addEventListener('pointerdown', (e) => {
        if (!ui.openMenuEl) return;
        if (e.target.closest && (e.target.closest('.ctx-menu') || e.target.closest('[data-action="track-menu"]'))) return;
        ui.closeMenu();
      }, true);
      window.addEventListener('resize', () => ui.closeMenu());
      window.addEventListener('blur', () => ui.closeMenu());
    }
  };
  ui.closeMenu = function () {
    const root = $('#menu-root');
    if (root) root.innerHTML = '';
    this.openMenuEl = null;
  };
  ui.menuAct = function (act, t, entry, anchor) {
    const P = NP.player;
    switch (act) {
      case 'play': {
        if (entry) {
          const idx = entry.tracks.findIndex((x) => x.id === t.id);
          if (idx >= 0) { P.playContext(entry.tracks, idx, entry.context); break; }
        }
        if (NP.providers.canPlay(t)) P.playTrack(t);
        else { NP.providers.openExternal(t); NP.toast('Трек откроется в сервисе', { type: 'info', sub: t.title }); }
        break;
      }
      case 'next': P.playNext(t); break;
      case 'queue': P.addToQueue(t); break;
      case 'like': P.toggleLike(t.id); break;
      case 'playlist': this.openAddToPlaylist(t.id); break;
      case 'album': {
        const al = NP.getAlbums().find((a) => a.tracks.some((x) => x.id === t.id));
        if (al) this.nav('#/album/' + encodeURIComponent(al.id));
        break;
      }
      case 'artist': if (t.artist) this.nav('#/artist/' + encodeURIComponent(t.artist)); break;
      case 'external': NP.providers.openExternal(t); break;
      case 'remove-local': P.removeLocalTrack(t.id); break;
      case 'remove-playlist':
        if (entry && entry.context) { P.removeFromPlaylist(entry.context.id, t.id); NP.toast('Трек убран из плейлиста', { type: 'info', duration: 1800 }); }
        break;
      default: break;
    }
  };
  ui.action('track-menu', function (el) { this.openTrackMenu(el.dataset.trackId, el); });
  ui.action('open-external', function (el) {
    const t = NP.getTrack(el.dataset.trackId);
    if (t) NP.providers.openExternal(t);
  });
  ui.action('copy-text', function (el) {
    U.copy(el.dataset.copy || '').then(() => NP.toast('Скопировано в буфер обмена', { type: 'success', duration: 1800 }))
      .catch(() => NP.toast('Не удалось скопировать', { type: 'error' }));
  });

  /* ================================================================ THEME STUDIO */
  ui.themeStudioHTML = function () {
    const st = NP.player.state;
    const mode = st.visualizer || NP.visualizer.DEFAULT_MODE;
    return `<div class="studio">
      <div class="studio-block">
        <div class="studio-label"><span>Тема оформления</span><small>Нажмите на карточку — тема применится мгновенно</small></div>
        <div class="theme-grid">${NP.THEMES.map((t) => `<button class="theme-card ${t.id === st.theme ? 'active' : ''}" data-studio-theme="${t.id}" type="button">
            <div class="theme-prev prev-${t.id}" style="--t1:${t.colors[0]};--t2:${t.colors[1]};--t3:${t.colors[2]}">
              <span class="tp-glow g1"></span><span class="tp-glow g2"></span>
              <span class="tp-side"><i></i><i></i><i></i><i></i></span>
              <span class="tp-hero"></span><span class="tp-row"><i></i><i></i></span>
              <span class="tp-play"></span>
            </div>
            <div class="theme-info"><div class="theme-name"><b>${esc(t.name)}</b><span class="theme-mode">${t.mode === 'light' ? 'Light' : 'Dark'}</span></div><span class="theme-ru">${esc(t.ru)}</span><small>${esc(t.desc)}</small></div>
            <span class="theme-check">${icon('check')}</span>
          </button>`).join('')}</div>
      </div>
      <div class="studio-cols">
        <div class="studio-block">
          <div class="studio-label"><span>Визуализатор</span><small>Реакция на звук в режиме «Сейчас играет»</small></div>
          <div class="chip-row">${NP.visualizer.MODES.map((m) => `<button class="chip ${m.id === mode ? 'active' : ''}" data-studio-viz="${m.id}" type="button">${icon(m.icon)}${esc(m.name)}</button>`).join('')}</div>
          <div class="studio-note">${icon('info')}<span>Визуализатор работает в Web Audio режиме. Если браузер не поддерживает анализ, включится мягкая имитация спектра.</span></div>
        </div>
        <div class="studio-block">
          <div class="studio-label"><span>Атмосфера</span><small>Фон и анимации</small></div>
          <label class="toggle-row"><span><b>Фоновая анимация</b><small>Лёгкое движение на фоне</small></span><button class="switch ${st.bgAnim ? 'on' : ''}" data-studio-toggle="bgAnim" role="switch" aria-checked="${st.bgAnim}" type="button"><i></i></button></label>
          <label class="toggle-row"><span><b>Меньше движения</b><small>Отключить плавные переходы и анимации</small></span><button class="switch ${st.reduceMotion ? 'on' : ''}" data-studio-toggle="reduceMotion" role="switch" aria-checked="${st.reduceMotion}" type="button"><i></i></button></label>
          <div class="studio-note">${icon('sparkles')}<span>Тема также переключается кнопкой в верхней панели или командой в палитре <kbd>Ctrl K</kbd>.</span></div>
        </div>
      </div>
    </div>`;
  };
  ui.openThemeStudio = function () {
    const m = NP.modal({
      eyebrow: 'Внешний вид', title: 'Студия тем', subtitle: 'Восемь спокойных палитр и светлая тема — переключаются мгновенно.',
      size: 'lg', className: 'studio-modal', body: this.themeStudioHTML(),
    });
    const wrap = m.wrap;
    wrap.addEventListener('click', (e) => {
      const card = e.target.closest('[data-studio-theme]');
      if (card) {
        const id = card.dataset.studioTheme;
        NP.player.setTheme(id);
        $$('.theme-card', wrap).forEach((c) => c.classList.toggle('active', c.dataset.studioTheme === id));
        const t = NP.THEMES.find((x) => x.id === id);
        if (t) { NP.toast('Тема: ' + t.name, { type: 'spark', sub: t.ru, duration: 1600 }); try { U.ripple && NP.ripple({ target: card, clientX: card.getBoundingClientRect().left + 20, clientY: card.getBoundingClientRect().top + 20 }); } catch (err) {} }
        return;
      }
      const viz = e.target.closest('[data-studio-viz]');
      if (viz) {
        NP.player.setVisualizer(viz.dataset.studioViz);
        $$('[data-studio-viz]', wrap).forEach((b) => b.classList.toggle('active', b.dataset.studioViz === viz.dataset.studioViz));
        return;
      }
      const sw = e.target.closest('[data-studio-toggle]');
      if (sw) {
        if (sw.dataset.studioToggle === 'bgAnim') NP.player.setBgAnim(!NP.player.state.bgAnim);
        else if (sw.dataset.studioToggle === 'reduceMotion') NP.player.setReduceMotion(!NP.player.state.reduceMotion);
        this.syncSwitches();
      }
    });
  };
  ui.action('set-theme', function (el) {
    const id = el.dataset.themeId;
    NP.player.setTheme(id);
    const t = NP.THEMES.find((x) => x.id === id);
    if (t) NP.toast('Тема: ' + t.name, { type: 'spark', sub: t.ru, duration: 1500 });
  });

  /* ================================================================ SETTINGS */
  ui.openSettings = function () {
    const st = NP.player.state;
    const body = `<div class="settings">
      <section class="set-sec">
        <h3>${icon('speed')}Воспроизведение</h3>
        <div class="set-row">
          <div class="set-info"><b>Кроссфейд</b><small>Плавный переход между треками очереди</small></div>
          <div class="set-ctrl set-xfade"><div class="slider" id="set-xfade"><div class="slider-track"><div class="slider-fill"></div></div><div class="slider-thumb"></div><div class="slider-tip"></div></div><span class="set-val" id="set-xfade-val">${st.crossfade || 0} с</span></div>
        </div>
        <div class="set-row">
          <div class="set-info"><b>Скорость</b><small>Тон меняется вместе со скоростью</small></div>
          <div class="chip-row">${SPEED_OPTS.map((s) => `<button class="chip sm ${st.speed === s ? 'active' : ''}" data-action="set-speed" data-speed="${s}" type="button">${s.toFixed(2).replace(/0$/, '')}×</button>`).join('')}</div>
        </div>
      </section>
      <section class="set-sec">
        <h3>${icon('palette')}Оформление</h3>
        <div class="set-row">
          <div class="set-info"><b>Тема</b><small>Сейчас активна: ${esc((NP.THEMES.find((t) => t.id === st.theme) || NP.THEMES[0]).name)}</small></div>
          <div class="set-ctrl"><button class="btn sm glass" data-action="open-theme-studio" type="button">${icon('palette')}Студия тем</button></div>
        </div>
        <div class="set-row">
          <div class="set-info"><b>Фоновая анимация</b><small>Лёгкое движение на фоне</small></div>
          <button class="switch ${st.bgAnim ? 'on' : ''}" data-setting-toggle="bgAnim" data-action="toggle-bg-anim" role="switch" aria-checked="${st.bgAnim}" type="button"><i></i></button>
        </div>
        <div class="set-row">
          <div class="set-info"><b>Меньше движения</b><small>Спокойные переходы без анимаций</small></div>
          <button class="switch ${st.reduceMotion ? 'on' : ''}" data-setting-toggle="reduceMotion" data-action="toggle-reduce-motion" role="switch" aria-checked="${st.reduceMotion}" type="button"><i></i></button>
        </div>
      </section>
      <section class="set-sec">
        <h3>${icon('moon')}Таймер сна</h3>
        <div class="chip-row">
          ${[15, 30, 45, 60, 90].map((n) => `<button class="chip sm" data-action="sleep-set" data-minutes="${n}" type="button">${n} мин</button>`).join('')}
          <button class="chip sm" data-action="sleep-set" data-minutes="end" type="button">Конец трека</button>
          <button class="chip sm" data-action="sleep-set" data-minutes="0" type="button">Выкл</button>
        </div>
        <p class="set-now js-sleep-now">${esc(sleepLabel())}</p>
      </section>
      <section class="set-sec">
        <h3>${icon('download')}Данные и резервная копия</h3>
        <p class="set-text">Плейлисты, лайки, история, настройки и подключения хранятся локально. Экспортируйте их в JSON, чтобы перенести на другой компьютер.</p>
        <div class="set-data-actions">
          <button class="btn sm glass" id="set-export" type="button">${icon('download')}Экспортировать данные</button>
          <button class="btn sm glass" id="set-import" type="button">${icon('upload')}Импортировать</button>
          <button class="btn sm ghost danger-text" id="set-reset" type="button">${icon('trash')}Сбросить всё</button>
          <button class="btn sm ghost" data-action="open-shortcuts" type="button">${icon('keyboard')}Горячие клавиши</button>
          <input type="file" id="set-import-file" accept="application/json,.json" hidden>
        </div>
      </section>
      <section class="set-sec" id="set-update">
        <h3>${icon('refresh')}Обновления</h3>
        <div class="set-row">
          <div class="set-info"><b>Версия Tishora</b><small class="js-upd-status">${esc(NP.updater ? NP.updater.statusText() : ('У вас версия ' + NP.APP_VERSION))}</small></div>
          <div class="set-ctrl set-upd-actions">
            <button class="btn sm glass js-upd-check" data-action="update-check" type="button">${icon('refresh')}Проверить обновления</button>
            <button class="btn sm primary js-upd-action" data-action="update-open" type="button" hidden></button>
          </div>
        </div>
        <p class="set-text js-upd-note"></p>
      </section>
      <p class="set-about">Tishora ${esc(NP.APP_VERSION)} · Яндекс Музыка, VK Музыка, Spotify и локальные файлы · <a href="https://qpepmep.github.io/Tishora/site/" target="_blank" rel="noopener">О Tishora на сайте</a></p>
    </div>`;
    const m = NP.modal({ eyebrow: 'Настройки', title: 'Настройки Tishora', size: 'md', className: 'settings-modal', body });
    const wrap = m.wrap;
    if (NP.updater && NP.updater.syncSettings) { try { NP.updater.syncSettings(wrap); } catch (e) {} }
    const xf = $('#set-xfade', wrap);
    if (xf) {
      const s = NP.slider(xf, {
        value: (st.crossfade || 0) / 12,
        tip: (v) => Math.round(v * 12) + ' с',
        onInput: (v) => { const l = $('#set-xfade-val', wrap); if (l) l.textContent = Math.round(v * 12) + ' с'; },
        onChange: (v) => { const sec = Math.round(v * 12); NP.player.setCrossfade(sec); const l = $('#set-xfade-val', wrap); if (l) l.textContent = sec + ' с'; },
      });
      this._setSlider = s;
    }
    const off = NP.bus.on('player:sleep', () => { const n = wrap.querySelector('.js-sleep-now'); if (n) n.textContent = sleepLabel(); });
    const origClose = m.close;
    m.close = () => { NP.bus.off('player:sleep', off); origClose(); };
    wrap.addEventListener('click', (e) => {
      const sp = e.target.closest('[data-action="set-speed"]');
      if (sp) $$('[data-action="set-speed"]', wrap).forEach((b) => b.classList.toggle('active', b === sp));
    });
    const exp = $('#set-export', wrap);
    if (exp) exp.addEventListener('click', () => this.exportData());
    const imp = $('#set-import', wrap), impFile = $('#set-import-file', wrap);
    if (imp && impFile) {
      imp.addEventListener('click', () => impFile.click());
      impFile.addEventListener('change', () => {
        const f = impFile.files && impFile.files[0];
        impFile.value = '';
        if (!f) return;
        const reader = new FileReader();
        reader.onload = () => {
          try {
            const data = JSON.parse(String(reader.result || '{}'));
            const keys = Object.keys(data).filter((k) => k.indexOf('tishora.') === 0 && typeof data[k] === 'string');
            if (!keys.length) throw new Error('В файле нет данных Tishora');
            keys.forEach((k) => { try { localStorage.setItem(k, data[k]); } catch (err) {} });
            NP.toast('Данные импортированы', { type: 'success', sub: 'Перезапускаем плеер…' });
            setTimeout(() => location.reload(), 800);
          } catch (err) { NP.toast('Не удалось импортировать', { type: 'error', sub: (err && err.message) || String(err) }); }
        };
        reader.readAsText(f);
      });
    }
    const rst = $('#set-reset', wrap);
    if (rst) rst.addEventListener('click', () => {
      NP.confirm({
        title: 'Сбросить Tishora?', text: 'Будут удалены все плейлисты, лайки, история, настройки, локальные файлы и подключённые сервисы. Действие необратимо.', confirm: 'Сбросить всё',
        onConfirm: () => {
          NP.store.clear();
          try { indexedDB.deleteDatabase('tishora-files'); } catch (err) {}
          setTimeout(() => location.reload(), 300);
        },
      });
    });
  };
  ui.exportData = function () {
    const data = {};
    try { Object.keys(localStorage).filter((k) => k.indexOf('tishora.') === 0).forEach((k) => { data[k] = localStorage.getItem(k); }); } catch (e) {}
    try {
      const blob = new Blob([JSON.stringify({ app: 'Tishora', version: 1, exportedAt: new Date().toISOString(), data }, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      const d = new Date();
      a.href = url;
      a.download = 'tishora-backup-' + d.getFullYear() + String(d.getMonth() + 1).padStart(2, '0') + String(d.getDate()).padStart(2, '0') + '.json';
      document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 4000);
      NP.toast('Резервная копия сохранена', { type: 'success', sub: a.download });
    } catch (e) { NP.toast('Экспорт не удался', { type: 'error', sub: String((e && e.message) || e) }); }
  };

  /* ================================================================ SHORTCUTS */
  ui.openShortcuts = function () {
    const body = `<div class="shortcuts">${SHORTCUTS.map((s) => `<div class="shortcut-row"><span class="shortcut-desc">${esc(s[1])}</span><kbd class="shortcut-keys">${esc(s[0])}</kbd></div>`).join('')}</div>
      <p class="set-about">В поле поиска и ввода горячие клавиши не срабатывают, кроме Esc и Ctrl+K.</p>`;
    NP.modal({ eyebrow: 'Справка', title: 'Горячие клавиши', size: 'sm', className: 'shortcuts-modal', body });
  };

  /* ================================================================ SLEEP */
  ui.openSleep = function () {
    const st = NP.player.state.sleep;
    const body = `<div class="sleep-box">
        <div class="sleep-now js-sleep-now">${icon('moon')}<span>${esc(sleepLabel())}</span></div>
        <div class="sleep-grid">${[15, 30, 45, 60, 90].map((m) => `<button class="sleep-opt" data-action="sleep-set" data-minutes="${m}" type="button"><b>${m}</b><span>минут</span></button>`).join('')}</div>
        <div class="sleep-actions">
          <button class="btn glass" data-action="sleep-set" data-minutes="end" type="button">${icon('music')}После текущего трека</button>
          <button class="btn ghost" data-action="sleep-set" data-minutes="0" type="button">${icon('x')}Выключить таймер</button>
        </div>
        <p class="set-text">Перед сном громкость плавно снизится до нуля, затем воспроизведение остановится.</p>
      </div>`;
    const m = NP.modal({ eyebrow: 'Таймер', title: 'Таймер сна', size: 'sm', body });
    const off = NP.bus.on('player:sleep', () => {
      const n = m.wrap.querySelector('.js-sleep-now span');
      if (n) n.textContent = sleepLabel();
      $$('[data-action="sleep-set"]', m.wrap).forEach((b) => {
        const mm = b.dataset.minutes, s = NP.player.state.sleep;
        b.classList.toggle('active', !!(s && ((mm === 'end' && s.mode === 'end') || (s.mode === 'minutes' && Number(mm) === s.minutes))));
      });
    });
    const orig = m.close;
    m.close = () => { NP.bus.off('player:sleep', off); orig(); };
  };

  /* ================================================================ PROFILE */
  ui.openProfile = function () {
    const st = NP.player.state;
    const hist = st.history || [];
    const uniq = {}; hist.forEach((h) => { uniq[h.id] = true; });
    const artists = {}, genres = {};
    hist.forEach((h) => {
      const t = NP.getTrack(h.id);
      if (!t) return;
      artists[t.artist] = (artists[t.artist] || 0) + 1;
      if (t.genre) genres[t.genre] = (genres[t.genre] || 0) + 1;
    });
    const topArtists = Object.keys(artists).map((k) => [k, artists[k]]).sort((a, b) => b[1] - a[1]).slice(0, 5);
    const favGenre = Object.keys(genres).map((k) => [k, genres[k]]).sort((a, b) => b[1] - a[1])[0];
    const events = hist.slice(0, 6);
    const listTracks = st.liked.length;
    const plCount = st.userPlaylists.length;
    const connected = ['spotify', 'yandex', 'vk'].filter((id) => NP.providers.state[id] && NP.providers.state[id].connected).length;
    const localN = (NP.localTracks || []).length;
    const ach = [
      { id: 'first', icon: 'play', title: 'Первый звук', desc: 'Запустить любой трек', done: hist.length > 0 },
      { id: 'ten', icon: 'headphones', title: 'В ритме', desc: '10 прослушиваний', done: hist.length >= 10 },
      { id: 'fifty', icon: 'radio', title: 'Меломан', desc: '50 прослушиваний', done: hist.length >= 50 },
      { id: 'liker', icon: 'heart', title: 'Ценитель', desc: '5 треков в «Мне нравится»', done: listTracks >= 5 },
      { id: 'curator', icon: 'list-music', title: 'Куратор', desc: 'Создать свой плейлист', done: plCount >= 1 },
      { id: 'collector', icon: 'folder', title: 'Коллекционер', desc: 'Добавить локальный файл', done: localN >= 1 },
      { id: 'explorer', icon: 'globe', title: 'Первопроходец', desc: 'Подключить внешний сервис', done: connected >= 1 },
      { id: 'stylist', icon: 'palette', title: 'Стилист', desc: 'Выбрать тему оформления', done: st.theme !== 'aurora' },
    ];
    const doneN = ach.filter((a) => a.done).length;
    const body = `<div class="profile">
        <div class="prof-top">
          <div class="prof-avatar"><span class="avatar-ring"></span><span>N</span></div>
          <div class="prof-id"><h3>Слушатель Tishora</h3><p>Вместе с Tishora с ${esc(fmtDate(hist.length ? hist[hist.length - 1].at || Date.now() : Date.now()))} · ${doneN} из ${ach.length} достижений</p></div>
          <div class="prof-ring" style="--p:${Math.round(doneN / ach.length * 360)}deg"><b>${doneN}/${ach.length}</b><span>целей</span></div>
        </div>
        <div class="prof-stats">
          <div><b>${hist.length}</b><span>прослушиваний</span></div>
          <div><b>${Object.keys(uniq).length}</b><span>уникальных треков</span></div>
          <div><b>${listTracks}</b><span>в избранном</span></div>
          <div><b>${plCount}</b><span>своих плейлистов</span></div>
          <div><b>${connected}</b><span>сервисов подключено</span></div>
          <div><b>${esc(favGenre ? favGenre[0] : '—')}</b><span>любимый жанр</span></div>
        </div>
        <div class="prof-cols">
          <div class="prof-col">
            <h4>${icon('mic')}Любимые исполнители</h4>
            ${topArtists.length ? topArtists.map((a, i) => `<div class="prof-bar-row"><span class="prof-rank">${i + 1}</span><span class="prof-name">${esc(a[0])}</span><span class="prof-bar"><i style="width:${Math.max(12, Math.round(a[1] / topArtists[0][1] * 100))}%"></i></span><b>${a[1]}</b></div>`).join('') : '<p class="set-text">Послушайте несколько треков, чтобы увидеть статистику.</p>'}
          </div>
          <div class="prof-col">
            <h4>${icon('clock')}Последние прослушивания</h4>
            ${events.length ? events.map((h) => { const t = NP.getTrack(h.id); return t ? `<button class="prof-event" data-action="profile-play" data-track-id="${esc(t.id)}" type="button"><img src="${esc(NP.coverFor(t))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=3'"><span><b>${esc(t.title)}</b><small>${esc(t.artist)} · ${esc(fmtDate(h.at || Date.now()))}</small></span>${icon('play')}</button>` : ''; }).join('') : '<p class="set-text">История пока пуста.</p>'}
          </div>
        </div>
        <div class="prof-ach">
          <h4>${icon('sparkles')}Достижения</h4>
          <div class="ach-grid">${ach.map((a) => `<div class="ach ${a.done ? 'done' : ''}"><span class="ach-ico">${icon(a.done ? 'check' : a.icon)}</span><div><b>${esc(a.title)}</b><small>${esc(a.desc)}</small></div></div>`).join('')}</div>
        </div>
      </div>`;
    NP.modal({ eyebrow: 'Профиль', title: 'Твой Tishora', subtitle: 'Статистика прослушиваний, достижения и последние треки.', size: 'lg', className: 'profile-modal', body });
  };
  ui.action('profile-play', function (el) {
    const t = NP.getTrack(el.dataset.trackId);
    if (t) { NP.closeTopModal && NP.closeTopModal(); NP.player.playTrack(t); }
  });

  /* ================================================================ PLAYLISTS */
  ui.openPlaylistForm = function (mode, pl) {
    const editing = mode === 'edit' && pl;
    const body = `<div class="pl-form">
        <label class="field"><span class="field-label">Название</span><input id="pl-form-title" type="text" maxlength="60" placeholder="Например, «Ночная поездка»" value="${esc(editing ? pl.title : '')}" autocomplete="off"></label>
        <label class="field"><span class="field-label">Описание <em>необязательно</em></span><textarea id="pl-form-desc" rows="3" maxlength="160" placeholder="Пара слов о настроении подборки">${esc(editing ? (pl.description || '') : '')}</textarea></label>
        <div class="pl-form-colors"><span class="field-label">Настроение</span><div class="chip-row" id="pl-form-colors">${[['#3ef0c2', '#8b5cf6'], ['#ff2e97', '#00e5ff'], ['#f59e0b', '#fb7185'], ['#38bdf8', '#6366f1'], ['#a3e635', '#0d9488'], ['#f472b6', '#c084fc']].map((c, i) => `<button class="color-dot ${i === 0 ? 'active' : ''}" data-color="${c[0]}|${c[1]}" style="--c1:${c[0]};--c2:${c[1]}" type="button" aria-label="Цветовая пара ${i + 1}"></button>`).join('')}</div></div>
        <p class="set-text">${editing ? 'Изменения применятся сразу после сохранения.' : 'После создания вы сможете добавлять треки через меню «⋯» у любого трека.'}</p>
      </div>`;
    const m = NP.modal({
      eyebrow: editing ? 'Редактирование' : 'Новый плейлист', title: editing ? 'Редактировать плейлист' : 'Создать плейлист', size: 'sm',
      body, footer: `<button class="btn ghost modal-cancel">Отмена</button><button class="btn primary modal-ok">${editing ? 'Сохранить' : 'Создать плейлист'}</button>`,
    });
    const wrap = m.wrap;
    let colors = editing ? (pl.colors || ['#3ef0c2', '#8b5cf6']).slice() : ['#3ef0c2', '#8b5cf6'];
    const input = $('#pl-form-title', wrap), desc = $('#pl-form-desc', wrap);
    $$('.color-dot', wrap).forEach((d) => d.classList.toggle('active', d.dataset.color === colors[0] + '|' + colors[1]));
    wrap.addEventListener('click', (e) => {
      const d = e.target.closest('.color-dot');
      if (!d) return;
      $$('.color-dot', wrap).forEach((x) => x.classList.toggle('active', x === d));
      colors = d.dataset.color.split('|');
    });
    wrap.querySelector('.modal-cancel').addEventListener('click', m.close);
    const submit = () => {
      const title = (input.value || '').trim();
      if (!title) { input.focus(); input.classList.add('shake'); setTimeout(() => input.classList.remove('shake'), 450); return; }
      const description = (desc.value || '').trim();
      if (editing) {
        NP.player.renamePlaylist(pl.id, title, description);
        const live = (NP.player.state.userPlaylists || []).find((p) => p.id === pl.id);
        if (live) { live.colors = colors; NP.player.emit('playlists'); NP.player.persist(); }
        NP.toast('Плейлист обновлён', { type: 'success', sub: title });
        m.close();
      } else {
        const np = NP.player.createPlaylist(title, description);
        const live = (NP.player.state.userPlaylists || []).find((p) => p.id === np.id);
        if (live) { live.colors = colors; NP.player.emit('playlists'); NP.player.persist(); }
        NP.toast('Плейлист создан', { type: 'success', sub: title });
        m.close();
        this.nav('#/playlist/' + encodeURIComponent(np.id));
      }
    };
    wrap.querySelector('.modal-ok').addEventListener('click', submit);
    input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); submit(); } });
    setTimeout(() => { try { input.focus(); } catch (e) {} }, 60);
  };
  ui.action('new-playlist', function () { this.openPlaylistForm('new'); });
  ui.action('edit-playlist', function (el) {
    const pl = (NP.player.state.userPlaylists || []).find((p) => p.id === el.dataset.id);
    if (!pl) return;
    this.openPlaylistForm('edit', pl);
  });
  ui.action('delete-playlist', function (el) {
    const id = el.dataset.id;
    const pl = (NP.player.state.userPlaylists || []).find((p) => p.id === id);
    if (!pl) return;
    NP.confirm({
      title: 'Удалить плейлист?', text: 'Плейлист «' + pl.title + '» будет удалён. Треки останутся в библиотеке.', confirm: 'Удалить',
      onConfirm: () => {
        NP.player.deletePlaylist(id);
        NP.toast('Плейлист удалён', { type: 'info', sub: pl.title });
        if (this.route.name === 'playlist' && this.route.params.id === id) this.nav('#/library');
      },
    });
  });
  ui.openAddToPlaylist = function (trackId) {
    const t = NP.getTrack(trackId);
    if (!t) return;
    const listHTML = () => {
      const pls = NP.player.state.userPlaylists || [];
      if (!pls.length) return `<div class="pick-empty">${icon('list-music')}<span>У вас пока нет своих плейлистов.<br>Создайте первый прямо ниже.</span></div>`;
      return pls.map((p) => {
        const has = (p.trackIds || []).indexOf(trackId) >= 0;
        return `<button class="pick-item ${has ? 'has' : ''}" data-pick-pl="${esc(p.id)}" type="button">
          <span class="pick-ico" style="--c1:${(p.colors || ['#3ef0c2', '#8b5cf6'])[0]};--c2:${(p.colors || ['#3ef0c2', '#8b5cf6'])[1]}">${icon('list-music')}</span>
          <span class="pick-main"><b>${esc(p.title)}</b><small>${ui.tracksWord((p.trackIds || []).length)}${has ? ' · уже добавлен' : ''}</small></span>
          <span class="pick-check">${icon(has ? 'check' : 'plus')}</span>
        </button>`;
      }).join('');
    };
    const body = `<div class="pick">
        <div class="pick-track"><img src="${esc(NP.coverFor(t))}" alt="" onerror="this.onerror=null;this.src='assets/logo.svg?v=3'"><div><b>${esc(t.title)}</b><span>${esc(t.artist)}</span></div></div>
        <div class="pick-list" id="pick-list">${listHTML()}</div>
        <div class="pick-new"><input id="pick-new-title" type="text" maxlength="60" placeholder="Название нового плейлиста" autocomplete="off"><button class="btn primary sm" id="pick-new-btn" type="button">${icon('plus')}Создать</button></div>
      </div>`;
    const m = NP.modal({ eyebrow: 'Плейлисты', title: 'Добавить в плейлист', size: 'sm', body });
    const wrap = m.wrap;
    const listBox = $('#pick-list', wrap);
    const refresh = () => { listBox.innerHTML = listHTML(); };
    listBox.addEventListener('click', (e) => {
      const b = e.target.closest('[data-pick-pl]');
      if (!b) return;
      const pl = (NP.player.state.userPlaylists || []).find((p) => p.id === b.dataset.pickPl);
      if (!pl) return;
      if ((pl.trackIds || []).indexOf(trackId) >= 0) { NP.toast('Трек уже в плейлисте', { type: 'info', sub: pl.title }); m.close(); return; }
      NP.player.addToPlaylist(pl.id, trackId);
      NP.toast('Добавлено в плейлист', { type: 'success', sub: pl.title + ' · ' + t.title });
      m.close();
    });
    const newInput = $('#pick-new-title', wrap);
    const create = () => {
      const title = (newInput.value || '').trim();
      if (!title) { newInput.focus(); newInput.classList.add('shake'); setTimeout(() => newInput.classList.remove('shake'), 450); return; }
      const p = NP.player.createPlaylist(title, '');
      NP.player.addToPlaylist(p.id, trackId);
      NP.toast('Плейлист создан', { type: 'success', sub: title + ' · добавлен 1 трек' });
      m.close();
    };
    $('#pick-new-btn', wrap).addEventListener('click', create);
    newInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); create(); } });
  };

  /* ================================================================ PROVIDERS */
  async function runProviderSync(id) {
    const P = NP.providers;
    if (id === 'spotify') return P.syncSpotify();
    if (id === 'yandex') return P.syncYandex();
    if (id === 'vk') return P.syncVk();
    return null;
  }
  function readProviderCard(id, btn) {
    const card = btn.closest ? btn.closest('.prov-card') : null;
    const cfg = {};
    if (card) $$('[data-provider-field]', card).forEach((inp) => { if (inp.dataset.provider === id) cfg[inp.dataset.providerField] = (inp.value || '').trim(); });
    return cfg;
  }
  function setBtnLoading(btn, on, text) {
    if (!btn) return;
    if (on) {
      if (!btn.dataset.orig) btn.dataset.orig = btn.innerHTML;
      btn.classList.add('is-loading'); btn.disabled = true;
      const span = btn.querySelector('span');
      btn.innerHTML = `<span class="spinner"></span>${esc(text || 'Подключаем…')}`;
    } else {
      btn.classList.remove('is-loading'); btn.disabled = false;
      if (btn.dataset.orig) { btn.innerHTML = btn.dataset.orig; delete btn.dataset.orig; }
    }
  }
  async function doProviderSync(id, btn, cfg) {
    const P = NP.providers, meta = NP.PROVIDERS_META[id] || {};
    if (id === 'vk' && cfg) cfg = Object.assign({}, cfg, { token: P.parseVkToken(cfg.token) });
    if (cfg && Object.keys(cfg).length) P.save(id, cfg);
    setBtnLoading(btn, true, 'Синхронизация…');
    try {
      await runProviderSync(id);
      NP.toast(id === 'vk' ? 'VK Музыка подключена' : (meta.name + ' подключён'), { type: 'success', sub: 'Плейлисты и треки импортированы в Tishora' });
    } catch (err) {
      NP.toast('Не удалось синхронизировать ' + meta.name, { type: 'error', sub: String((err && err.message) || err) });
    } finally {
      if (btn && btn.isConnected) setBtnLoading(btn, false);
    }
  }
  /* Вход через VK: в Tishora.exe открывается встроенное окно VK, токен приходит
     событием tishora:vk-login. В браузере кнопка — обычная ссылка на страницу входа. */
  let vkLoginBtn = null, vkLoginBusy = false;
  function vkLoginReset() {
    const btn = vkLoginBtn;
    vkLoginBtn = null; vkLoginBusy = false;
    if (btn && btn.isConnected) setBtnLoading(btn, false);
  }
  ui.action('vk-login', async function (el) {
    const api = window.pywebview && window.pywebview.api;
    if (!api || typeof api.vk_login !== 'function') {
      NP.toast('Вход через VK откроется в браузере', { type: 'info', sub: 'После входа скопируйте ссылку из адресной строки и вставьте её в «Уже есть токен или ссылка»' });
      try { window.open(NP.VK_AUTH_URL, '_blank', 'noopener'); } catch (e) {}
      return;
    }
    if (vkLoginBusy) { try { await api.vk_login(); } catch (e) {} return; }
    vkLoginBusy = true;
    vkLoginBtn = el;
    setBtnLoading(el, true, 'Ожидаем вход…');
    try {
      const res = await api.vk_login();
      if (res && res.ok === false) {
        vkLoginReset();
        NP.toast('Не удалось открыть окно входа VK', { type: 'error', sub: String(res.error || 'Попробуйте ещё раз') });
      }
    } catch (err) {
      vkLoginReset();
      NP.toast('Не удалось открыть окно входа VK', { type: 'error', sub: String((err && err.message) || err) });
    }
  });
  window.addEventListener('tishora:vk-login', async function (e) {
    const d = (e && e.detail) || {};
    vkLoginReset();
    if (!d.ok) {
      if (d.error === 'cancelled') NP.toast('Вход через VK отменён', { type: 'info', sub: 'Окно входа закрыто' });
      else NP.toast('Не удалось войти через VK', { type: 'error', sub: String(d.error || 'Попробуйте ещё раз') });
      return;
    }
    const P = NP.providers;
    const token = P.parseVkToken(d.token);
    if (!token) { NP.toast('VK не вернул токен', { type: 'error', sub: 'Попробуйте войти ещё раз' }); return; }
    await doProviderSync('vk', null, { token: token });
  });
  /* Вход через Spotify (Authorization Code + PKCE): в Tishora.exe открывается встроенное окно
     входа, код возвращается событием tishora:spotify-login; в браузере — всплывающее окно,
     а если оно заблокировано, вход продолжится перенаправлением на этой же вкладке. */
  let spotifyLoginBtn = null, spotifyLoginBusy = false;
  function spotifyLoginReset() {
    const btn = spotifyLoginBtn;
    spotifyLoginBtn = null; spotifyLoginBusy = false;
    if (btn && btn.isConnected) setBtnLoading(btn, false);
  }
  ui.action('spotify-login', async function (el) {
    const P = NP.providers;
    const cfg = readProviderCard('spotify', el);
    const prev = (P.cfg.spotify || {});
    if (cfg.clientId !== undefined && cfg.clientId !== (prev.clientId || '')) P.save('spotify', { clientId: cfg.clientId });
    if (spotifyLoginBusy) { NP.toast('Окно входа Spotify уже открыто', { type: 'info', sub: 'Завершите вход в открывшемся окне' }); return; }
    if (!P.spotifyClientId()) { NP.toast('Укажите Client ID приложения Spotify', { type: 'info', sub: 'Client ID и Redirect URI показаны в карточке Spotify' }); this.focusProviderField('spotify', 'clientId', el); return; }
    spotifyLoginBusy = true;
    spotifyLoginBtn = el;
    setBtnLoading(el, true, 'Ожидаем вход…');
    try {
      const res = await P.spotifyLogin();
      if (res && (res.pending || res.redirected)) return; /* ждём событие из окна exe или новую страницу после редиректа */
      spotifyLoginReset();
      if (res && res.cancelled) NP.toast('Вход через Spotify отменён', { type: 'info', sub: 'Окно входа закрыто' });
      else if (res && res.ok === false) NP.toast('Не удалось войти в Spotify', { type: 'error', sub: String(res.error || 'Попробуйте ещё раз') });
    } catch (err) {
      spotifyLoginReset();
      NP.toast('Не удалось войти в Spotify', { type: 'error', sub: String((err && err.message) || err) });
    }
  });
  window.addEventListener('tishora:spotify-login', async function (e) {
    const d = (e && e.detail) || {};
    spotifyLoginReset();
    const P = NP.providers;
    await P.spotifyFinishLogin({
      code: d.code || '', state: d.state || '',
      error: d.ok ? '' : (d.error || 'cancelled'),
      errorDescription: d.errorDescription || '',
    });
  });
  ui.action('connect-provider', async function (el) {
    const id = el.dataset.provider;
    const P = NP.providers, meta = NP.PROVIDERS_META[id] || {};
    const cfg = readProviderCard(id, el);
    // Яндекс: вход по коду устройства (кнопка «Войти через Яндекс»). Ручной токен — только через «Подключить по токену».
    if (id === 'yandex') { NP.toast('Нажмите «Войти через Яндекс»', { type: 'info', sub: 'Или раскройте «Ручной токен и прокси»' }); return; }
    if (id === 'spotify') {
      cfg.token = (cfg.token || '').replace(/^Bearer\s+/i, '');
      if (!cfg.token) { NP.toast('Вставьте access token Spotify', { type: 'info', sub: 'Или нажмите «Войти через Spotify» — вход в один клик' }); this.focusProviderField(id, 'token', el); return; }
      if (cfg.clientId !== undefined) { const c = { token: cfg.token }; if (cfg.clientId) c.clientId = cfg.clientId; await doProviderSync('spotify', el, c); return; }
      await doProviderSync('spotify', el, { token: cfg.token });
      return;
    }
    if (id === 'yandex' && !cfg.token) { NP.toast('Укажите OAuth-токен Яндекса', { type: 'info' }); this.focusProviderField('yandex', 'token', el); return; }
    if (id === 'vk') {
      cfg.token = P.parseVkToken(cfg.token);
      if (!cfg.token) { NP.toast('Укажите ссылку после входа или токен VK', { type: 'info', sub: 'Нажмите «Войти через VK» или вставьте ссылку с access_token' }); this.focusProviderField('vk', 'token', el); return; }
    }
    await doProviderSync(id, el, cfg);
  });
  ui.action('yandex-login', async function (el) {
    const P = NP.providers;
    const cfg = readProviderCard('yandex', el);
    const prevProxy = (P.cfg.yandex || {}).proxy || '';
    if (cfg.proxy !== undefined && cfg.proxy !== prevProxy) P.save('yandex', { proxy: cfg.proxy });
    let device;
    try {
      device = await P.yandexDeviceStart();
    } catch (err) {
      NP.toast('Вход через Яндекс недоступен', { type: 'error', sub: String((err && err.message) || err) });
      return;
    }
    const url = device.verificationUrl || 'https://ya.ru/device';
    const expiresAt = device.startedAt + device.expiresIn * 1000;
    let cancelled = false, settled = false, tickTimer = null;
    const fmtLeft = (ms) => { const s = Math.max(0, Math.ceil(ms / 1000)); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };
    const m = NP.modal({
      eyebrow: 'Яндекс Музыка',
      title: 'Вход через Яндекс',
      subtitle: 'Введите код на сайте Яндекса — пароль вводится только там.',
      size: 'sm',
      className: 'device-modal',
      body: `<div class="device-flow" data-device-flow>
          <ol class="device-steps">
            <li class="active" data-step="open"><span>1</span><div><b>Откройте «ya.ru/device»</b><small>Страница откроется в браузере — или нажмите кнопку ниже.</small></div></li>
            <li class="active" data-step="code"><span>2</span><div><b>Введите код</b><small>Код действует ${Math.round(device.expiresIn / 60)} мин и виден только на этом экране.</small></div></li>
            <li data-step="wait"><span>3</span><div><b>Подтвердите вход</b><small>Tishora сама завершит вход и синхронизирует музыку.</small></div></li>
          </ol>
          <div class="device-code-box">
            <div class="device-code-label">Код для входа</div>
            <div class="device-code" data-device-code>${esc(device.userCode)}</div>
            <button class="btn ghost sm" data-device-copy type="button">${icon('link')}Копировать код</button>
          </div>
          <div class="device-status" data-device-status>
            <span class="spinner"></span>
            <span data-device-status-text>Ожидаем подтверждение…</span>
            <span class="device-timer" data-device-timer>${fmtLeft(expiresAt - Date.now())}</span>
          </div>
          <a class="btn primary yandex-login-btn device-open" href="${esc(url)}" target="_blank" rel="noopener">${icon('external')}Открыть ya.ru/device</a>
        </div>`,
      footer: `<button class="btn ghost" data-device-cancel type="button">Отмена</button>`,
      onClose: () => { cancelled = true; if (tickTimer) { clearInterval(tickTimer); tickTimer = null; } },
    });
    const wrap = m.wrap;
    const q = (sel) => wrap.querySelector(sel);
    const stopTimer = () => { if (tickTimer) { clearInterval(tickTimer); tickTimer = null; } };
    const setStatus = (text, mode) => {
      const box = q('[data-device-status]');
      if (!box) return;
      box.classList.remove('ok', 'warn', 'err');
      if (mode) box.classList.add(mode);
      const sp = box.querySelector('.spinner');
      if (sp) sp.style.display = mode ? 'none' : '';
      const t = q('[data-device-status-text]');
      if (t) t.textContent = text;
    };
    const markStep = (name, cls) => { const li = q('[data-step="' + name + '"]'); if (li) li.classList.add(cls); };
    const bindCancel = () => { const c = q('[data-device-cancel]'); if (c) c.addEventListener('click', () => m.close()); };
    const showRetry = (text, mode, retryLabel) => {
      settled = true;
      stopTimer();
      const tm = q('[data-device-timer]'); if (tm) tm.textContent = '0:00';
      setStatus(text, mode);
      const link = q('.device-open'); if (link) link.remove();
      const copy = q('[data-device-copy]'); if (copy) copy.disabled = true;
      const box = q('.device-code-box'); if (box) box.classList.add('expired');
      const foot = wrap.querySelector('.modal-foot');
      if (foot) foot.innerHTML = `<button class="btn ghost" data-device-cancel type="button">Закрыть</button><button class="btn primary" data-device-retry type="button">${icon('refresh')}${esc(retryLabel || 'Получить новый код')}</button>`;
      bindCancel();
      const retry = q('[data-device-retry]');
      if (retry) retry.addEventListener('click', () => {
        m.close();
        const b = document.querySelector('#prov-yandex [data-action="yandex-login"]');
        if (b) b.click();
      });
    };
    const copyBtn = q('[data-device-copy]');
    if (copyBtn) copyBtn.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(device.userCode);
        NP.toast('Код скопирован', { type: 'success', sub: device.userCode });
      } catch (e) {
        NP.toast('Не удалось скопировать код', { type: 'info', sub: 'Выделите код на экране вручную' });
      }
    });
    bindCancel();
    tickTimer = setInterval(() => {
      const left = expiresAt - Date.now();
      const tm = q('[data-device-timer]');
      if (tm) tm.textContent = fmtLeft(left);
      if (left <= 0) stopTimer();
    }, 250);
    /* Пытаемся сразу открыть страницу Яндекса в браузере (в exe — в системном браузере);
       если всплывающее окно заблокировано, в окне остаётся кнопка «Открыть ya.ru/device». */
    try { window.open(url, '_blank', 'noopener'); } catch (e) {}
    let res;
    try {
      res = await P.yandexDeviceComplete(device, {
        shouldStop: () => cancelled || settled || !wrap.isConnected,
        onStatus: (s) => {
          if (settled || cancelled) return;
          if (s.state === 'ok') {
            settled = true;
            stopTimer();
            markStep('wait', 'active');
            setStatus('Вход подтверждён! Синхронизируем музыку…', 'ok');
            const foot = wrap.querySelector('.modal-foot'); if (foot) foot.innerHTML = '';
            const link = q('.device-open'); if (link) link.remove();
            const copy = q('[data-device-copy]'); if (copy) copy.disabled = true;
          } else if (s.state === 'pending') {
            markStep('wait', 'active');
            setStatus('Ожидаем подтверждение на сайте Яндекса…', '');
          } else if (s.state === 'slow_down') {
            setStatus('Яндекс просит подождать — проверяем чуть реже…', '');
          } else if (s.state === 'retry') {
            setStatus('Нет связи с oauth.yandex.ru — пробуем ещё раз…', 'warn');
          }
        },
      });
    } catch (err) {
      res = { ok: false, reason: 'error', message: String((err && err.message) || err) };
    }
    if (res.ok) {
      settled = true;
      stopTimer();
      if (res.syncError) {
        NP.toast('Вход выполнен, но синхронизация не удалась', { type: 'info', sub: res.syncError });
      } else {
        const imp = P.state.yandex.imported || {};
        const n = (imp.tracks || []).length;
        NP.toast('Яндекс Музыка подключена', { type: 'success', sub: n ? ('Импортировано треков: ' + n) : 'Аккаунт подключён' });
      }
      setTimeout(() => { if (wrap.isConnected) m.close(); }, 700);
      return;
    }
    if (res.reason === 'cancelled') return;
    if (wrap.isConnected && !cancelled) {
      if (res.reason === 'expired') showRetry('Срок действия кода истёк. Получите новый код.', 'warn', 'Получить новый код');
      else if (res.reason === 'denied') showRetry('Вход отклонён на сайте Яндекса. Попробуйте ещё раз.', 'err', 'Попробовать снова');
      else showRetry('Не удалось войти: ' + (res.message || 'неизвестная ошибка'), 'err', 'Попробовать снова');
    }
  });
  ui.action('connect-yandex-token', async function (el) {
    const P = NP.providers;
    const cfg = readProviderCard('yandex', el);
    if (!cfg.token) { NP.toast('Укажите OAuth-токен Яндекса', { type: 'info' }); this.focusProviderField('yandex', 'token', el); return; }
    await doProviderSync('yandex', el, cfg);
  });
  ui.action('sync-provider', async function (el) {
    const id = el.dataset.provider;
    const cfg = readProviderCard(id, el);
    await doProviderSync(id, el, cfg);
  });
  ui.focusProviderField = function (id, field, btn) {
    const card = btn && btn.closest ? btn.closest('.prov-card') : $('#prov-' + id);
    if (!card) return;
    const inp = card.querySelector('[data-provider-field="' + field + '"]');
    if (inp) {
      const det = inp.closest('details');
      if (det && !det.open) det.open = true;
      inp.focus(); inp.classList.add('shake'); setTimeout(() => inp.classList.remove('shake'), 450);
    }
  };
  ui.action('disconnect-provider', function (el) {
    const id = el.dataset.provider, meta = NP.PROVIDERS_META[id] || {};
    NP.confirm({
      title: 'Отключить ' + (meta.name || id) + '?', text: 'Импортированные треки и плейлисты этого сервиса исчезнут из Tishora. Токены будут удалены с устройства.', confirm: 'Отключить',
      onConfirm: () => NP.providers.disconnect(id),
    });
  });

  /* ================================================================ COMMAND PALETTE */
  ui.paletteCommands = function () {
    const cmds = [], P = NP.player, st = P.state, cur = P.current();
    [['Главная', 'home', 'home'], ['Поиск', 'search', 'search'], ['Библиотека', 'library', 'library'], ['Мне нравится', 'heart', 'liked'], ['Локальные файлы', 'folder', 'local'], ['Недавно прослушано', 'clock', 'recent'], ['Сервисы и интеграции', 'plug', 'integrations'], ['Что нового', 'sparkles', 'versions']].forEach((n) => {
      cmds.push({ group: 'Навигация', label: n[0], sub: 'Перейти в раздел', icon: n[1], type: 'nav', value: '#/' + n[2], keywords: 'перейти открыть раздел ' + n[0] });
    });
    cmds.push({ group: 'Воспроизведение', label: st.playing ? 'Пауза' : 'Играть', sub: 'Пробел', icon: st.playing ? 'pause' : 'play', type: 'act', value: 'toggle-play', keywords: 'play pause музыка пуск стоп' });
    cmds.push({ group: 'Воспроизведение', label: 'Следующий трек', sub: 'N', icon: 'next', type: 'act', value: 'next', keywords: 'skip вперёд' });
    cmds.push({ group: 'Воспроизведение', label: 'Предыдущий трек', sub: 'P', icon: 'prev', type: 'act', value: 'prev', keywords: 'назад' });
    cmds.push({ group: 'Воспроизведение', label: 'Смешать всю музыку', sub: 'Случайный порядок', icon: 'shuffle', type: 'act', value: 'shuffle-all', keywords: 'shuffle случайно перемешать всё' });
    cmds.push({ group: 'Воспроизведение', label: st.shuffle ? 'Выключить перемешивание' : 'Включить перемешивание', sub: 'S', icon: 'shuffle', type: 'act', value: 'toggle-shuffle', keywords: 'shuffle' });
    cmds.push({ group: 'Воспроизведение', label: 'Повтор: ' + ({ off: 'выключен', all: 'все треки', one: 'один трек' }[st.repeat] || 'выкл'), sub: 'R — переключить', icon: 'repeat', type: 'act', value: 'cycle-repeat', keywords: 'repeat повтор' });
    cmds.push({ group: 'Воспроизведение', label: st.muted ? 'Включить звук' : 'Выключить звук', sub: 'M', icon: st.muted ? 'volume-2' : 'volume-x', type: 'act', value: 'toggle-mute', keywords: 'mute звук тишина' });
    if (cur) cmds.push({ group: 'Воспроизведение', label: P.isLiked(cur.id) ? 'Убрать трек из «Мне нравится»' : 'Добавить трек в «Мне нравится»', sub: cur.title + ' · L', icon: 'heart', type: 'act', value: 'toggle-like', keywords: 'лайк нравится избранное' });
    cmds.push({ group: 'Воспроизведение', label: 'Очередь воспроизведения', sub: 'Q', icon: 'queue', type: 'act', value: 'toggle-queue', keywords: 'queue очередь панель' });
    cmds.push({ group: 'Воспроизведение', label: 'Текст песни', sub: 'Панель', icon: 'mic', type: 'act', value: 'toggle-lyrics', keywords: 'lyrics текст слова' });
    cmds.push({ group: 'Воспроизведение', label: 'Режим «Сейчас играет»', sub: 'F', icon: 'maximize', type: 'act', value: 'open-nowplaying', keywords: 'now playing полноэкранный' });
    cmds.push({ group: 'Воспроизведение', label: 'Таймер сна', sub: 'Остановить музыку по таймеру', icon: 'moon', type: 'act', value: 'open-sleep', keywords: 'sleep сон таймер' });
    cmds.push({ group: 'Настройки', label: 'Студия тем', sub: '8 спокойных тем', icon: 'palette', type: 'act', value: 'open-theme-studio', keywords: 'темы оформление студия дизайн' });
    cmds.push({ group: 'Настройки', label: 'Настройки', sub: 'Звук, данные, оформление', icon: 'settings', type: 'act', value: 'open-settings', keywords: 'settings настройки параметры' });
    cmds.push({ group: 'Настройки', label: 'Горячие клавиши', sub: 'Справка', icon: 'keyboard', type: 'act', value: 'open-shortcuts', keywords: 'shortcuts клавиши справка' });
    cmds.push({ group: 'Настройки', label: 'Профиль и статистика', sub: 'Достижения и история', icon: 'user', type: 'act', value: 'open-profile', keywords: 'profile профиль статистика достижения' });
    NP.THEMES.forEach((t) => cmds.push({ group: 'Темы', label: 'Тема: ' + t.name, sub: t.ru + ' · ' + t.desc, icon: 'palette', type: 'theme', value: t.id, keywords: 'тема оформление theme ' + t.id + ' ' + t.ru }));
    ['yandex', 'vk', 'spotify'].forEach((id) => (NP.providers.playlists(id) || []).forEach((p) => cmds.push({ group: 'Плейлисты', label: p.title, sub: 'Из сервиса · ' + ui.tracksWord((p.trackIds || []).length), icon: 'list-music', type: 'playlist', value: p.id, keywords: 'плейлист подборка слушать ' + p.title })));
    (st.userPlaylists || []).forEach((p) => cmds.push({ group: 'Плейлисты', label: p.title, sub: 'Мой плейлист · ' + ui.tracksWord((p.trackIds || []).length), icon: 'list-music', type: 'playlist', value: p.id, keywords: 'плейлист мой ' + p.title }));
    NP.allTracks().slice(0, 300).forEach((t) => cmds.push({ group: 'Треки', label: t.title, sub: t.artist, icon: 'music', type: 'track', value: t.id, cover: NP.coverFor(t), keywords: 'трек песня слушать ' + t.artist + ' ' + (t.album || '') + ' ' + (t.genre || '') }));
    return cmds;
  };
  function norm(s) { return String(s || '').toLowerCase().replace(/ё/g, 'е'); }
  ui.paletteFilter = function (q) {
    const tokens = norm(q).split(/\s+/).filter(Boolean);
    const all = this.paletteCommands();
    if (!tokens.length) return all.slice(0, 40);
    const scored = [];
    all.forEach((c) => {
      const hay = norm(c.label + ' ' + (c.sub || '') + ' ' + (c.keywords || ''));
      if (!tokens.every((tk) => hay.indexOf(tk) >= 0)) return;
      const lbl = norm(c.label);
      let score = 0;
      if (lbl === norm(q)) score += 100;
      if (lbl.indexOf(norm(q)) === 0) score += 40; else if (lbl.indexOf(norm(q)) >= 0) score += 20;
      scored.push({ c, score });
    });
    scored.sort((a, b) => b.score - a.score);
    return scored.slice(0, 40).map((x) => x.c);
  };
  ui.openPalette = function () {
    if (this._paletteOpen) return;
    const root = $('#palette-root');
    const q0 = (this.route.name === 'search' ? (this.searchQuery || '') : '').trim();
    root.innerHTML = `<div class="palette-scrim"><div class="palette" role="dialog" aria-modal="true" aria-label="Командная палитра">
        <div class="palette-top"><span class="palette-ico">${icon('search')}</span><input id="palette-input" type="text" placeholder="Команда, раздел, трек или тема…" autocomplete="off" spellcheck="false" aria-label="Поиск команд"><kbd>Esc</kbd></div>
        <div class="palette-list" id="palette-list" role="listbox"></div>
        <div class="palette-foot"><span><kbd>↑</kbd><kbd>↓</kbd> навигация</span><span><kbd>Enter</kbd> выбрать</span><span>Tishora Command Palette</span></div>
      </div></div>`;
    this._paletteOpen = true;
    this._palSel = 0;
    this._palItems = [];
    const input = $('#palette-input', root), list = $('#palette-list', root), scrim = root.querySelector('.palette-scrim');
    input.value = q0;
    if (q0) { try { input.setSelectionRange(q0.length, q0.length); } catch (e) {} }
    const render = () => {
      const q = input.value.trim();
      const items = this.paletteFilter(q);
      if (q) items.unshift({ group: 'Поиск', label: 'Искать «' + q + '» в каталоге', sub: 'Открыть страницу поиска', icon: 'search', type: 'search', value: q });
      this._palItems = items;
      if (this._palSel >= items.length) this._palSel = Math.max(0, items.length - 1);
      if (this._palSel < 0) this._palSel = 0;
      let html = '', lastGroup = null;
      items.forEach((c, i) => {
        if (c.group !== lastGroup) { lastGroup = c.group; html += `<div class="palette-group">${esc(c.group)}</div>`; }
        const mark = c.type === 'theme' && NP.player.state.theme === c.value ? `<span class="palette-badge">активна</span>` : '';
        html += `<button class="palette-item ${i === this._palSel ? 'sel' : ''}" data-pal-idx="${i}" role="option" type="button">
          <span class="palette-item-ico">${c.cover ? `<img src="${esc(c.cover)}" alt="">` : icon(c.icon || 'dot')}</span>
          <span class="palette-item-main"><b>${esc(c.label)}</b>${c.sub ? `<small>${esc(c.sub)}</small>` : ''}</span>${mark}
        </button>`;
      });
      if (!items.length) html = `<div class="palette-empty">${icon('search')}<span>Ничего не найдено. Попробуйте «тема», «очередь» или «настройки».</span></div>`;
      list.innerHTML = html;
      const sel = list.querySelector('.palette-item.sel');
      if (sel && sel.scrollIntoView) sel.scrollIntoView({ block: 'nearest' });
    };
    const run = (c) => { if (!c) return; this.closePalette(); this.runPaletteCommand(c); };
    this._palRender = render;
    this._palRun = run;
    render();
    input.addEventListener('input', () => { this._palSel = 0; render(); });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown') { e.preventDefault(); if (this._palItems.length) { this._palSel = (this._palSel + 1) % this._palItems.length; render(); } }
      else if (e.key === 'ArrowUp') { e.preventDefault(); if (this._palItems.length) { this._palSel = (this._palSel - 1 + this._palItems.length) % this._palItems.length; render(); } }
      else if (e.key === 'Enter') { e.preventDefault(); run(this._palItems[this._palSel]); }
      else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); this.closePalette(); }
      else if (e.key === 'Tab') { e.preventDefault(); }
    });
    scrim.addEventListener('pointerdown', (e) => { if (e.target === scrim) this.closePalette(); });
    list.addEventListener('click', (e) => {
      const b = e.target.closest('[data-pal-idx]');
      if (b) run(this._palItems[Number(b.dataset.palIdx)]);
    });
    list.addEventListener('pointermove', (e) => {
      const b = e.target.closest('[data-pal-idx]');
      if (!b) return;
      const i = Number(b.dataset.palIdx);
      if (i !== this._palSel) { this._palSel = i; $$('.palette-item', list).forEach((x) => x.classList.toggle('sel', Number(x.dataset.palIdx) === i)); }
    });
    setTimeout(() => { try { input.focus(); } catch (e) {} }, 30);
  };
  ui.closePalette = function () {
    this._paletteOpen = false;
    this._palItems = [];
    const root = $('#palette-root');
    if (root) root.innerHTML = '';
  };
  ui.runPaletteCommand = function (c) {
    const fake = { dataset: {} };
    try {
      if (c.type === 'nav') this.nav(c.value);
      else if (c.type === 'act') { if (this.gated && !this.gateAllows(c.value)) { this.syncGate(); return; } const fn = this.actions[c.value]; if (fn) fn.call(this, fake); }
      else if (c.type === 'theme') {
        NP.player.setTheme(c.value);
        const t = NP.THEMES.find((x) => x.id === c.value);
        if (t) NP.toast('Тема: ' + t.name, { type: 'spark', sub: t.ru, duration: 1500 });
      } else if (c.type === 'playlist') {
        this.nav('#/playlist/' + encodeURIComponent(c.value));
      } else if (c.type === 'track') {
        const list = NP.allTracks();
        const idx = list.findIndex((t) => t.id === c.value);
        if (idx >= 0) NP.player.playContext(list, idx, { type: 'library', id: 'all', name: 'Вся музыка' });
      } else if (c.type === 'search') {
        this.setSearch(c.value);
        this.nav('#/search');
        setTimeout(() => { const si = $('#search-input'); if (si) { si.focus(); try { si.setSelectionRange(si.value.length, si.value.length); } catch (e) {} } }, 90);
      }
    } catch (err) {
      console.error('[palette]', err);
      NP.toast('Не удалось выполнить команду', { type: 'error', sub: String((err && err.message) || err) });
    }
  };

  /* ================================================================ BOOT WIRING */
  // Routes that need live values on render
  NP.bus.on('player:theme', () => {
    if (ui._paletteOpen && ui._palRender) ui._palRender();
  });
  NP.bus.on('player:settings', () => {
    if (ui._paletteOpen && ui._palRender) ui._palRender();
  });
})();
