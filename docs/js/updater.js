/* Tishora updater: проверка обновлений на GitHub, загрузка и установка в Tishora.exe.
   В браузере (веб-версия) обновление не требуется — страница всегда получает свежий код с сайта. */
(function () {
  'use strict';
  const NP = window.NP;
  const U = NP.utils, $ = U.$, esc = U.esc, icon = NP.icon;

  const POLL_MS = 250;
  const AUTO_CHECK_DELAY = 1400;
  const RECHECK_MS = 3 * 60 * 60 * 1000;
  const FOCUS_RECHECK_MS = 20 * 60 * 1000;

  function bridge() {
    const a = window.pywebview && window.pywebview.api;
    return a && typeof a.update_check === 'function' && typeof a.update_status === 'function' && typeof a.update_download === 'function' && typeof a.update_install === 'function' ? a : null;
  }

  function fmtSize(n) {
    n = Number(n || 0);
    if (!n) return '';
    if (n >= 1024 * 1024) return (n / (1024 * 1024)).toFixed(1).replace('.', ',') + ' МБ';
    if (n >= 1024) return Math.round(n / 1024) + ' КБ';
    return n + ' Б';
  }

  function fmtDate(iso) {
    if (!iso) return '';
    const d = new Date(iso);
    if (isNaN(d.getTime())) return '';
    try { return d.toLocaleDateString('ru-RU', { day: 'numeric', month: 'long', year: 'numeric' }); } catch (e) { return ''; }
  }

  /* Описание выпуска из GitHub (markdown-подобный текст) -> безопасный HTML списком и абзацами. */
  function formatNotes(raw) {
    const lines = String(raw || '').replace(/\r\n?/g, '\n').split('\n');
    const out = [];
    let list = [];
    const flush = () => {
      if (list.length) { out.push('<ul>' + list.map((x) => '<li>' + esc(x) + '</li>').join('') + '</ul>'); list = []; }
    };
    for (const line of lines) {
      const t = line.trim();
      if (!t) { flush(); continue; }
      const m = /^(?:[-*•—])\s+(.*)$/.exec(t);
      if (m) { list.push(m[1].replace(/\*\*/g, '').replace(/`/g, '')); continue; }
      const h = /^#{1,6}\s+(.*)$/.exec(t);
      if (h) { flush(); out.push('<h4>' + esc(h[1].replace(/^\*+|\*+$/g, '')) + '</h4>'); continue; }
      flush();
      out.push('<p>' + esc(t.replace(/\*\*/g, '').replace(/`/g, '')) + '</p>');
    }
    flush();
    return out.join('');
  }

  const updater = {
    inited: false,
    started: false,
    supported: false,
    snapshot: null,
    lastCheckAt: 0,
    toastVersion: '',
    autoInstall: false,
    _installRequested: false,
    _installScheduled: false,
    _poll: null,
    _modal: null,
    _settingsWrap: null,

    phase() { return (this.snapshot && this.snapshot.phase) || 'idle'; },

    init() {
      if (this.inited) return;
      this.inited = true;
      window.addEventListener('pywebviewready', () => this.ensureStart());
      this.ensureStart();
      this.syncAll();
    },

    /* Запускаем фоновую проверку, только когда мы внутри Tishora.exe и доступен мост pywebview. */
    ensureStart() {
      if (this.started) return;
      if (!NP.providers || !NP.providers.localShell) { this.syncAll(); return; }
      const api = bridge();
      if (!api) return;
      this.started = true;
      this.supported = true;
      api.update_status().then((s) => { if (s && s.ok) this.apply(s); }).catch(() => {});
      setTimeout(() => this.check(false), AUTO_CHECK_DELAY);
      setInterval(() => { if (this.canAutoCheck()) this.check(false); }, RECHECK_MS);
      window.addEventListener('focus', () => {
        if (Date.now() - this.lastCheckAt > FOCUS_RECHECK_MS && this.canAutoCheck()) this.check(false);
      });
      this.syncAll();
    },

    canAutoCheck() {
      return this.supported && ['idle', 'uptodate', 'available', 'error'].indexOf(this.phase()) >= 0;
    },

    apply(snap, opts) {
      if (!snap) return;
      opts = opts || {};
      const prevPhase = this.phase();
      this.snapshot = snap;
      const ph = snap.phase || 'idle';
      if (!opts.local && ph === 'available' && snap.latest && this.toastVersion !== snap.latest
          && ['available', 'downloading', 'ready'].indexOf(prevPhase) < 0) {
        this.toastVersion = snap.latest;
        NP.toast('Вышла версия ' + snap.latest, {
          type: 'spark',
          sub: 'Tishora обновится сама — или нажмите «Обновить»',
          duration: 9000,
          action: { label: 'Обновить', onClick: () => this.openModal() },
        });
      }
      if (ph === 'downloading') this.startPolling();
      else this.stopPolling();
      if (ph === 'ready' && this.autoInstall && !this._installRequested && !this._installScheduled) {
        this._installScheduled = true;
        this.autoInstall = false;
        setTimeout(() => { this._installScheduled = false; this.startInstall(); }, 600);
      } else if (ph !== 'ready' && ph !== 'installing') {
        this._installRequested = false;
        this._installScheduled = false;
      }
      this.syncAll();
    },

    /* ------------------------------------------------------------ check */
    async check(force, manual) {
      if (!this.supported) {
        if (manual) NP.toast('Веб-версия всегда актуальна', { type: 'info', sub: 'Обновление приходит при перезагрузке страницы' });
        return null;
      }
      const api = bridge();
      if (!api) return null;
      if (!manual && !this.canAutoCheck()) return this.snapshot;
      if (manual) {
        const prev = this.snapshot || { ok: true, current: NP.APP_VERSION };
        this.apply(Object.assign({}, prev, { phase: 'checking', error: '' }), { local: true });
      }
      let res = null;
      try { res = await api.update_check(!!force); } catch (e) { res = null; }
      this.lastCheckAt = Date.now();
      if (res && res.ok) {
        this.apply(res);
      } else if (manual) {
        this.apply(Object.assign({}, this.snapshot || { ok: true, current: NP.APP_VERSION }, { phase: 'error', error: 'Не удалось проверить обновления' }));
      }
      if (manual) {
        const ph = this.phase();
        if (ph === 'uptodate') NP.toast('У вас последняя версия', { type: 'success', sub: 'Tishora ' + (NP.APP_VERSION || ''), duration: 2600 });
        else if (ph === 'available' || ph === 'ready') this.openModal();
        else if (ph === 'error') NP.toast('Не удалось проверить обновления', { type: 'error', sub: (this.snapshot && this.snapshot.error) || 'Попробуйте позже' });
      }
      return this.snapshot;
    },

    /* ------------------------------------------------------------ download / install */
    startPolling() {
      if (this._poll) return;
      this._poll = setInterval(() => this.poll(), POLL_MS);
      this.poll();
    },

    stopPolling() {
      if (this._poll) { clearInterval(this._poll); this._poll = null; }
    },

    poll() {
      if (!this.supported || this.phase() !== 'downloading') { this.stopPolling(); return; }
      const api = bridge();
      if (!api) return;
      api.update_status().then((s) => {
        if (!s || !s.ok) return;
        if (this.phase() !== 'downloading') return;
        this.apply(s);
      }).catch(() => {});
    },

    async startUpdate() {
      if (!this.supported) return;
      const ph = this.phase();
      if (ph === 'ready') { this.startInstall(); return; }
      if (ph === 'downloading' || ph === 'installing') return;
      const api = bridge();
      if (!api) return;
      this.autoInstall = true;
      this._installRequested = false;
      this._installScheduled = false;
      let res = null;
      try { res = await api.update_download(); } catch (e) { res = null; }
      if (res && res.ok) this.apply(res);
      else this.apply(Object.assign({}, this.snapshot || { ok: true, current: NP.APP_VERSION }, { phase: 'error', error: 'Не удалось начать загрузку обновления' }));
    },

    async startInstall() {
      if (!this.supported || this._installRequested) return;
      if (this.phase() !== 'ready') return;
      const api = bridge();
      if (!api) return;
      this._installRequested = true;
      let res = null;
      try { res = await api.update_install(); } catch (e) { res = null; }
      if (res && res.ok) {
        this.apply(res);
        if (res.phase === 'error') this._installRequested = false;
      } else {
        this._installRequested = false;
        this.apply(Object.assign({}, this.snapshot || { ok: true, current: NP.APP_VERSION }, { phase: 'error', error: 'Не удалось запустить установку' }));
      }
    },

    /* ------------------------------------------------------------ modal */
    openModal() {
      if (this._modal && this._modal.wrap && this._modal.wrap.isConnected) { this.updateModal(true); return; }
      if (!this.supported) return;
      const s = this.snapshot || {};
      const latest = s.latest || '';
      const m = NP.modal({
        eyebrow: 'Обновление',
        title: latest ? ('Вышла версия ' + esc(latest)) : 'Обновление Tishora',
        size: 'sm',
        className: 'update-modal',
        body: this.modalBodyHTML(),
        footer: this.modalFooterHTML(),
        onClose: () => { this._modal = null; },
      });
      this._modal = { wrap: m.wrap, close: m.close, key: '' };
      this.updateModal(true);
    },

    closeModal() {
      const m = this._modal;
      this._modal = null;
      if (m && m.close) { try { m.close(); } catch (e) {} }
    },

    modalBodyHTML() {
      const s = this.snapshot || {};
      const cur = s.current || NP.APP_VERSION;
      const latest = s.latest || '';
      const ph = s.phase || 'idle';
      const sizeTxt = fmtSize(s.size || s.total || 0);
      const dateTxt = fmtDate(s.publishedAt);
      const meta = [sizeTxt, dateTxt].filter(Boolean).join(' · ');
      const notes = formatNotes(s.notes || '');
      let status = '';
      if (ph === 'downloading') {
        const pct = Math.round((s.progress || 0) * 100);
        const total = s.total || s.size || 0;
        status = `<div class="upd-progress">
            <div class="upd-bar"><i data-upd-bar style="width:${Math.max(2, Math.min(100, pct))}%"></i></div>
            <div class="upd-progress-row"><span data-upd-progress-text>Загрузка… ${pct}%</span><span>${esc(fmtSize(s.received || 0))}${total ? ' из ' + esc(fmtSize(total)) : ''}</span></div>
          </div>`;
      } else if (ph === 'installing' || ph === 'ready') {
        status = `<div class="upd-progress ready">
            <div class="upd-bar"><i data-upd-bar style="width:100%"></i></div>
            <div class="upd-progress-row"><span data-upd-progress-text>${ph === 'installing' ? 'Перезапускаем Tishora…' : 'Обновление загружено и готово к установке'}</span><span>${ph === 'installing' ? '' : esc(sizeTxt)}</span></div>
          </div>`;
      } else if (ph === 'checking') {
        status = `<div class="upd-progress ready"><div class="upd-progress-row"><span data-upd-progress-text>Проверяем обновления…</span><span></span></div></div>`;
      }
      const error = ph === 'error' && s.error ? `<div class="upd-error">${icon('alert')}<span>${esc(s.error)}</span></div>` : '';
      const links = `<div class="upd-links">
          <a href="${esc(s.pageUrl || NP.RELEASES_URL)}" target="_blank" rel="noopener">${icon('external')}Страница выпуска</a>
          ${s.url || NP.DOWNLOAD_URL ? `<a href="${esc(s.url || NP.DOWNLOAD_URL)}" target="_blank" rel="noopener">${icon('download')}Скачать вручную</a>` : ''}
        </div>`;
      return `<div class="upd-vers"><span class="upd-cur">${esc(cur)}</span><span class="upd-arrow">${icon('arrow-right')}</span><span class="upd-new">${esc(latest || '—')}</span>${meta ? `<span class="upd-meta">${esc(meta)}</span>` : ''}</div>
        ${notes ? `<div class="upd-notes">${notes}</div>` : '<p class="set-text upd-empty">Описание выпуска не указано.</p>'}
        ${status}${error}${links}`;
    },

    modalFooterHTML() {
      const s = this.snapshot || {};
      const ph = s.phase || 'idle';
      let primary;
      if (ph === 'downloading') primary = `<button class="btn primary" type="button" disabled>${icon('download')}Загружаем…</button>`;
      else if (ph === 'installing') primary = `<button class="btn primary" type="button" disabled>${icon('refresh')}Перезапускаем…</button>`;
      else if (ph === 'ready') primary = `<button class="btn primary" type="button" data-action="update-install">${icon('refresh')}Установить и перезапустить</button>`;
      else if (ph === 'error') primary = `<button class="btn primary" type="button" data-action="update-install">${icon('refresh')}Повторить</button>`;
      else if (ph === 'checking' || ph === 'uptodate') primary = `<button class="btn primary" type="button" data-action="update-install" disabled>${icon('download')}Обновить</button>`;
      else primary = `<button class="btn primary" type="button" data-action="update-install">${icon('download')}Обновить до ${esc(s.latest || '')}</button>`;
      const later = ph === 'installing' ? '' : `<button class="btn ghost" type="button" data-action="update-later">Позже</button>`;
      return later + primary;
    },

    updateModal(force) {
      const m = this._modal;
      if (!m || !m.wrap || !m.wrap.isConnected) { if (m) this._modal = null; return; }
      const s = this.snapshot || {};
      const ph = s.phase || 'idle';
      const key = [ph, s.latest || '', s.current || '', s.error || '', s.size || '', s.notes || ''].join('|');
      if (force || key !== m.key) {
        m.key = key;
        const body = m.wrap.querySelector('.modal-body');
        const foot = m.wrap.querySelector('.modal-foot');
        if (body) body.innerHTML = this.modalBodyHTML();
        if (foot) foot.innerHTML = this.modalFooterHTML();
        return;
      }
      if (ph === 'downloading') {
        const pct = Math.round((s.progress || 0) * 100);
        const bar = m.wrap.querySelector('[data-upd-bar]');
        if (bar) bar.style.width = Math.max(2, Math.min(100, pct)) + '%';
        const txt = m.wrap.querySelector('[data-upd-progress-text]');
        if (txt) txt.textContent = 'Загрузка… ' + pct + '%';
        const row = m.wrap.querySelector('.upd-progress-row span:last-child');
        const total = s.total || s.size || 0;
        if (row) row.textContent = fmtSize(s.received || 0) + (total ? ' из ' + fmtSize(total) : '');
      }
    },

    /* ------------------------------------------------------------ UI sync */
    syncAll() {
      this.syncChip();
      this.syncBanner();
      this.updateModal();
      this.syncSettings();
    },

    syncChip() {
      const chip = $('#update-chip');
      if (!chip) return;
      const s = this.snapshot;
      if (!this.supported || !s) { chip.hidden = true; return; }
      const ph = s.phase || 'idle';
      const pct = Math.round((s.progress || 0) * 100);
      let show = false, text = '', ico = 'download', busy = false;
      if (ph === 'available' && s.latest) { show = true; text = 'Обновить до ' + s.latest; }
      else if (ph === 'downloading') { show = true; text = 'Загрузка… ' + pct + '%'; }
      else if (ph === 'ready' && s.latest) { show = true; text = 'Установить ' + s.latest; ico = 'refresh'; }
      else if (ph === 'installing') { show = true; text = 'Перезапускаем…'; ico = 'refresh'; busy = true; }
      chip.hidden = !show;
      chip.classList.toggle('busy', busy);
      chip.title = text;
      const t = $('#update-chip-text');
      if (t) t.textContent = text;
      const i = chip.querySelector('.update-chip-ico');
      if (i && (i.dataset.icon !== ico || !i.firstChild)) { i.dataset.icon = ico; i.innerHTML = icon(ico); }
    },

    syncBanner() {
      const b = $('#upd-banner');
      if (!b) return;
      const s = this.snapshot;
      if (!this.supported || !s) { b.hidden = true; return; }
      const ph = s.phase || 'idle';
      const show = (ph === 'available' || ph === 'downloading' || ph === 'ready' || ph === 'installing') && !!s.latest;
      b.hidden = !show;
      if (!show) return;
      const pct = Math.round((s.progress || 0) * 100);
      const title = $('#upd-banner-title'), sub = $('#upd-banner-sub'), btnText = $('#upd-banner-btn-text'), btn = $('#upd-banner-btn');
      if (title) title.textContent = 'Доступна версия ' + s.latest;
      if (sub) sub.textContent = ph === 'available' ? 'Tishora обновится сама — или нажмите кнопку, чтобы загрузить обновление и перезапуститься.'
        : ph === 'downloading' ? ('Загружаем обновление… ' + pct + '%')
          : ph === 'ready' ? 'Обновление загружено и готово к установке.'
            : 'Перезапускаем Tishora…';
      if (btnText) btnText.textContent = ph === 'downloading' ? ('Загрузка… ' + pct + '%') : ph === 'installing' ? 'Перезапускаем…' : 'Обновить до ' + s.latest;
      if (btn) {
        btn.disabled = (ph === 'downloading' || ph === 'installing');
        btn.dataset.action = ph === 'ready' ? 'update-install' : 'update-open';
      }
    },

    statusText() {
      const s = this.snapshot;
      const cur = (s && s.current) || NP.APP_VERSION;
      if (!this.supported) return 'У вас версия ' + cur + ' · веб-версия';
      if (!s) return 'У вас версия ' + cur + ' · проверяем обновления…';
      const ph = s.phase || 'idle';
      if (ph === 'available' || ph === 'ready') return 'Доступна версия ' + s.latest + ' — сейчас у вас ' + cur;
      if (ph === 'downloading') return 'Загружаем обновление ' + s.latest + '… ' + Math.round((s.progress || 0) * 100) + '%';
      if (ph === 'installing') return 'Перезапускаем Tishora…';
      if (ph === 'checking') return 'Проверяем обновления…';
      if (ph === 'error') return s.error || 'Не удалось проверить обновления';
      if (ph === 'uptodate') return 'У вас последняя версия — ' + cur;
      return 'У вас версия ' + cur;
    },

    syncSettings(wrap) {
      if (wrap) this._settingsWrap = wrap;
      const w = this._settingsWrap;
      if (!w || !w.isConnected || !w.querySelector('#set-update')) return;
      const box = w.querySelector('#set-update');
      const st = box.querySelector('.js-upd-status');
      if (st) st.textContent = this.statusText();
      const note = box.querySelector('.js-upd-note');
      if (note) note.textContent = this.supported
        ? 'Tishora сама проверяет выпуски на GitHub и показывает кнопку «Обновить до …», когда выходит новая версия. Обновление скачивается с GitHub и заменяет Tishora.exe.'
        : 'Веб-версия обновляется сама: когда выйдет новая версия, просто перезагрузите страницу. Приложение для Windows обновляется прямо из окна Tishora.';
      const ph = this.phase();
      const checkBtn = box.querySelector('.js-upd-check');
      if (checkBtn) {
        checkBtn.hidden = !this.supported;
        checkBtn.disabled = !this.supported || ph === 'checking' || ph === 'downloading' || ph === 'installing';
      }
      const action = box.querySelector('.js-upd-action');
      if (action) {
        if (this.supported && (ph === 'available' || ph === 'ready') && this.snapshot && this.snapshot.latest) {
          action.hidden = false;
          action.disabled = false;
          action.dataset.action = ph === 'ready' ? 'update-install' : 'update-open';
          action.innerHTML = icon(ph === 'ready' ? 'refresh' : 'download') + (ph === 'ready' ? 'Установить и перезапустить' : 'Обновить до ' + esc(this.snapshot.latest));
        } else if (this.supported && ph === 'downloading') {
          action.hidden = false;
          action.disabled = true;
          action.dataset.action = 'update-open';
          action.innerHTML = icon('download') + 'Загрузка… ' + Math.round((this.snapshot && this.snapshot.progress || 0) * 100) + '%';
        } else {
          action.hidden = true;
          action.disabled = false;
        }
      }
    },
  };

  /* ------------------------------------------------------------ actions */
  NP.ui.action('update-open', function () { NP.updater.openModal(); });
  NP.ui.action('update-check', function () { NP.updater.check(true, true); });
  NP.ui.action('update-install', function () {
    const ph = NP.updater.phase();
    if (ph === 'ready') NP.updater.startInstall();
    else if (ph === 'available' || ph === 'error') NP.updater.startUpdate();
    else if (ph === 'downloading' || ph === 'installing') NP.updater.openModal();
  });
  NP.ui.action('update-later', function () { NP.updater.closeModal(); });

  NP.updater = updater;
})();
