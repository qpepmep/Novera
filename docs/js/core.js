/* Tishora core: helpers, icons, storage, toasts, modals */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));

  const utils = {
    $, $$,
    el(html) {
      const t = document.createElement('template');
      t.innerHTML = html.trim();
      return t.content.firstElementChild;
    },
    esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    },
    clamp(v, a, b) { return Math.min(b, Math.max(a, v)); },
    lerp(a, b, t) { return a + (b - a) * t; },
    fmtTime(sec) {
      if (!isFinite(sec) || sec < 0) sec = 0;
      sec = Math.floor(sec);
      const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
      return h ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}` : `${m}:${String(s).padStart(2, '0')}`;
    },
    fmtCount(n) {
      if (n == null) return '0';
      if (n >= 1e9) return (n / 1e9).toFixed(1).replace('.', ',') + ' млрд';
      if (n >= 1e6) return (n / 1e6).toFixed(1).replace('.', ',') + ' млн';
      if (n >= 1e3) return (n / 1e3).toFixed(1).replace('.', ',') + ' тыс.';
      return String(n);
    },
    timeAgo(ts) {
      const d = (Date.now() - ts) / 1000;
      if (d < 45) return 'только что';
      if (d < 3600) return Math.floor(d / 60) + ' мин назад';
      if (d < 86400) return Math.floor(d / 3600) + ' ч назад';
      if (d < 172800) return 'вчера';
      if (d < 604800) return Math.floor(d / 86400) + ' дн назад';
      return new Date(ts).toLocaleDateString('ru-RU', { day: 'numeric', month: 'short' });
    },
    hash(str) {
      let h = 0;
      for (let i = 0; i < String(str).length; i++) h = (Math.imul(31, h) + String(str).charCodeAt(i)) | 0;
      return Math.abs(h);
    },
    uid(prefix = 'id') {
      return prefix + '_' + Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
    },
    debounce(fn, ms = 300) {
      let t;
      return function (...a) { clearTimeout(t); t = setTimeout(() => fn.apply(this, a), ms); };
    },
    throttle(fn, ms = 100) {
      let last = 0, timer = null;
      return function (...a) {
        const now = performance.now(), left = ms - (now - last);
        if (left <= 0) { last = now; fn.apply(this, a); }
        else { clearTimeout(timer); timer = setTimeout(() => { last = performance.now(); fn.apply(this, a); }, left); }
      };
    },
    shuffle(arr) {
      const a = arr.slice();
      for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; }
      return a;
    },
    isTyping(e) {
      const t = e.target;
      return t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable);
    },
    greeting() {
      const h = new Date().getHours();
      if (h < 5) return 'Доброй ночи';
      if (h < 12) return 'Доброе утро';
      if (h < 18) return 'Добрый день';
      return 'Добрый вечер';
    },
    rgba(hex, a) {
      const m = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex || '');
      if (!m) return `rgba(62,240,194,${a})`;
      return `rgba(${parseInt(m[1], 16)},${parseInt(m[2], 16)},${parseInt(m[3], 16)},${a})`;
    },
    async copy(text) {
      try { await navigator.clipboard.writeText(text); return true; } catch (e) { return false; }
    },
    sleep(ms) { return new Promise((r) => setTimeout(r, ms)); },
  };
  NP.utils = utils;
  NP.$ = $;
  NP.$$ = $$;

  /* ------------------------------------------------------------------ icons */
  const FILLED = new Set(['play', 'pause', 'heart-fill', 'dots', 'star-fill', 'spark', 'dot']);
  const ICONS = {
    play: '<polygon points="7 4 20 12 7 20 7 4"/>',
    pause: '<rect x="6" y="4" width="4.2" height="16" rx="1.4"/><rect x="13.8" y="4" width="4.2" height="16" rx="1.4"/>',
    prev: '<polygon points="19 20 9 12 19 4 19 20"/><rect x="4" y="4" width="2.4" height="16" rx="1.2"/>',
    next: '<polygon points="5 4 15 12 5 20 5 4"/><rect x="17.6" y="4" width="2.4" height="16" rx="1.2"/>',
    shuffle: '<path d="M16 3h5v5"/><path d="M4 20 21 3"/><path d="M21 16v5h-5"/><path d="M15 15l6 6"/><path d="M4 4l5 5"/>',
    repeat: '<path d="m17 2 4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/>',
    'repeat-1': '<path d="m17 2 4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/><path d="M11 10.5h1.6V15"/>',
    'volume-2': '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/><path d="M19 5a10 10 0 0 1 0 14"/>',
    'volume-1': '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/>',
    'volume-x': '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="m16 9 6 6M22 9l-6 6"/>',
    heart: '<path d="M20.8 4.6a5.5 5.5 0 0 0-7.8 0L12 5.7l-1.1-1.1a5.5 5.5 0 0 0-7.8 7.8l1.1 1.1L12 21.2l7.8-7.7 1-1.1a5.5 5.5 0 0 0 0-7.8Z"/>',
    'heart-fill': '<path d="M20.8 4.6a5.5 5.5 0 0 0-7.8 0L12 5.7l-1.1-1.1a5.5 5.5 0 0 0-7.8 7.8l1.1 1.1L12 21.2l7.8-7.7 1-1.1a5.5 5.5 0 0 0 0-7.8Z"/>',
    search: '<circle cx="11" cy="11" r="7.5"/><path d="m21 21-4.6-4.6"/>',
    home: '<path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/><path d="M9 22V12h6v10"/>',
    library: '<path d="M4 3h3v18H4zM10 3h3v18h-3z"/><path d="m17 4 3 .8-4.2 16.4-3-.8z"/>',
    disc: '<circle cx="12" cy="12" r="9.5"/><circle cx="12" cy="12" r="2.8"/><circle cx="12" cy="12" r="6" opacity=".35"/>',
    music: '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>',
    'list-music': '<path d="M21 15V6"/><circle cx="18.5" cy="18" r="2.5"/><path d="M12 12H3M16 6H3M12 18H3"/>',
    queue: '<path d="M3 6h12M3 12h12M3 18h8"/><path d="m18 12 4 3-4 3z"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    minus: '<path d="M5 12h14"/>',
    dots: '<circle cx="5" cy="12" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="19" cy="12" r="1.6"/>',
    'chevron-left': '<path d="m15 18-6-6 6-6"/>',
    'chevron-right': '<path d="m9 18 6-6-6-6"/>',
    'chevron-down': '<path d="m6 9 6 6 6-6"/>',
    'chevron-up': '<path d="m18 15-6-6-6 6"/>',
    x: '<path d="M18 6 6 18M6 6l12 12"/>',
    check: '<path d="m20 6-11 11-5-5"/>',
    menu: '<path d="M3 6h18M3 12h18M3 18h18"/>',
    'arrow-left': '<path d="M19 12H5M12 19l-7-7 7-7"/>',
    'arrow-right': '<path d="M5 12h14M12 5l7 7-7 7"/>',
    'arrow-up-right': '<path d="M7 17 17 7M8 7h9v9"/>',
    settings: '<circle cx="12" cy="12" r="3.2"/><path d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.7 1.7 0 0 0-1.87-.34 1.7 1.7 0 0 0-1 1.55V21a2 2 0 1 1-4 0v-.09a1.7 1.7 0 0 0-1.1-1.55 1.7 1.7 0 0 0-1.87.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.7 1.7 0 0 0 4.6 15a1.7 1.7 0 0 0-1.55-1H3a2 2 0 1 1 0-4h.09A1.7 1.7 0 0 0 4.6 9a1.7 1.7 0 0 0-.34-1.87l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.7 1.7 0 0 0 9 4.6a1.7 1.7 0 0 0 1-1.55V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 1 1.55 1.7 1.7 0 0 0 1.87-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.7 1.7 0 0 0 19.4 9v.09a1.7 1.7 0 0 0 1.55 1H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.51 1Z"/>',
    sliders: '<path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3"/><path d="M1 14h6M9 8h6M17 16h6"/>',
    keyboard: '<rect x="2" y="5" width="20" height="14" rx="3"/><path d="M6 9h.01M10 9h.01M14 9h.01M18 9h.01M6 13h.01M10 13h.01M14 13h.01M18 13h.01M7 16h10"/>',
    palette: '<circle cx="13.5" cy="6.5" r=".8"/><circle cx="17.5" cy="10.5" r=".8"/><circle cx="8.5" cy="7.5" r=".8"/><circle cx="6.5" cy="12.5" r=".8"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.93 0 1.65-.75 1.65-1.69 0-.44-.18-.84-.44-1.12-.29-.29-.44-.65-.44-1.13a1.64 1.64 0 0 1 1.67-1.67h2c3.05 0 5.56-2.5 5.56-5.55C21.97 6.01 17.46 2 12 2Z"/>',
    plug: '<path d="M12 22v-5M9 8V2M15 8V2M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/>',
    clock: '<circle cx="12" cy="12" r="9.5"/><path d="M12 6.5V12l3.5 2"/>',
    moon: '<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"/>',
    trash: '<path d="M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M10 11v6M14 11v6"/>',
    edit: '<path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.12 2.12 0 0 1 3 3L12 15l-4 1 1-4Z"/>',
    external: '<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><path d="M15 3h6v6M10 14 21 3"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5M12 15V3"/>',
    upload: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 8 5-5 5 5M12 3v12"/>',
    folder: '<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2Z"/>',
    grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
    list: '<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/>',
    mic: '<path d="M12 2a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v1a7 7 0 0 1-14 0v-1M12 18v4M8 22h8"/>',
    maximize: '<path d="M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M16 21h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3"/>',
    minimize: '<path d="M8 3v3a2 2 0 0 1-2 2H3M21 8h-3a2 2 0 0 1-2-2V3M16 21v-3a2 2 0 0 1 2-2h3M3 16h3a2 2 0 0 1 2 2v3"/>',
    'minimize-2': '<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/>',
    sparkles: '<path d="m12 3 1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9L12 3Z"/><path d="m19 15 .9 2.1L22 18l-2.1.9L19 21l-.9-2.1L16 18l2.1-.9L19 15Z"/>',
    spark: '<path d="M12 2c.6 5.4 4.6 9.4 10 10-5.4.6-9.4 4.6-10 10-.6-5.4-4.6-9.4-10-10 5.4-.6 9.4-4.6 10-10Z"/>',
    drag: '<circle cx="9" cy="6" r="1.3"/><circle cx="15" cy="6" r="1.3"/><circle cx="9" cy="12" r="1.3"/><circle cx="15" cy="12" r="1.3"/><circle cx="9" cy="18" r="1.3"/><circle cx="15" cy="18" r="1.3"/>',
    link: '<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7L12 5"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7L12 19"/>',
    cloud: '<path d="M18 10h-1.3A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10Z"/>',
    refresh: '<path d="M21 2v6h-6"/><path d="M3 12a9 9 0 0 1 15-6.7L21 8"/><path d="M3 22v-6h6"/><path d="M21 12a9 9 0 0 1-15 6.7L3 16"/>',
    info: '<circle cx="12" cy="12" r="9.5"/><path d="M12 16v-5M12 8h.01"/>',
    alert: '<path d="M10.3 3.7 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.7a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4M12 17h.01"/>',
    user: '<path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>',
    globe: '<circle cx="12" cy="12" r="9.5"/><path d="M2.5 12h19M12 2.5a15 15 0 0 1 0 19 15 15 0 0 1 0-19Z"/>',
    wave: '<path d="M2 12c2 0 2-5 4-5s2 10 4 10 2-7 4-7 2 4 4 4 2-2 4-2"/>',
    radio: '<circle cx="12" cy="12" r="2"/><path d="M16.2 7.8a6 6 0 0 1 0 8.4M7.8 16.2a6 6 0 0 1 0-8.4M19.1 4.9a10 10 0 0 1 0 14.2M4.9 19.1a10 10 0 0 1 0-14.2"/>',
    star: '<path d="m12 2.5 2.9 5.9 6.5.9-4.7 4.6 1.1 6.5-5.8-3-5.8 3 1.1-6.5L2.6 9.3l6.5-.9Z"/>',
    'star-fill': '<path d="m12 2.5 2.9 5.9 6.5.9-4.7 4.6 1.1 6.5-5.8-3-5.8 3 1.1-6.5L2.6 9.3l6.5-.9Z"/>',
    logout: '<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5M21 12H9"/>',
    login: '<path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"/><path d="m10 17 5-5-5-5M15 12H3"/>',
    key: '<circle cx="7.5" cy="15.5" r="4.5"/><path d="m21 2-9.6 9.6M15.5 7.5l3 3L22 7l-3-3"/>',
    headphones: '<path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3ZM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3Z"/>',
    'play-circle': '<circle cx="12" cy="12" r="9.5"/><path d="m10 8 6 4-6 4Z"/>',
    dot: '<circle cx="12" cy="12" r="4"/>',
    filter: '<path d="M22 3H2l8 9.5V19l4 2v-8.5Z"/>',
    speed: '<path d="M12 14 16 9"/><path d="M3.3 19a10 10 0 1 1 17.4 0"/>',
    sliders2: '<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>',
  };

  function icon(name, cls = '') {
    const p = ICONS[name] || ICONS.music;
    const filled = FILLED.has(name);
    return `<svg class="ico ${cls}" viewBox="0 0 24 24" fill="${filled ? 'currentColor' : 'none'}" stroke="${filled ? 'none' : 'currentColor'}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${p}</svg>`;
  }
  NP.icon = icon;
  NP.hydrateIcons = function (root = document) {
    $$('[data-icon]', root).forEach((n) => { n.innerHTML = icon(n.dataset.icon); });
  };

  /* ------------------------------------------------------------------ store */
  const PREFIX = 'tishora.';
  const LEGACY_PREFIX = 'novera.';
  /* До 2.0.0 настройки и входы хранились под старым именем: один раз переносим их. */
  try {
    const legacyKeys = [];
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i);
      if (k && k.indexOf(LEGACY_PREFIX) === 0) legacyKeys.push(k);
    }
    legacyKeys.forEach((k) => {
      const next = PREFIX + k.slice(LEGACY_PREFIX.length);
      try {
        if (localStorage.getItem(next) == null) localStorage.setItem(next, localStorage.getItem(k));
        localStorage.removeItem(k);
      } catch (e) { /* quota */ }
    });
  } catch (e) { /* storage disabled */ }
  NP.store = {
    get(key, fallback = null) {
      try { const raw = localStorage.getItem(PREFIX + key); return raw == null ? fallback : JSON.parse(raw); }
      catch (e) { return fallback; }
    },
    set(key, val) {
      try { localStorage.setItem(PREFIX + key, JSON.stringify(val)); } catch (e) { /* quota */ }
    },
    del(key) { try { localStorage.removeItem(PREFIX + key); localStorage.removeItem(LEGACY_PREFIX + key); } catch (e) {} },
    clear() { try { Object.keys(localStorage).filter((k) => k.startsWith(PREFIX) || k.startsWith(LEGACY_PREFIX)).forEach((k) => localStorage.removeItem(k)); } catch (e) {} },
  };

  /* ------------------------------------------------------------------ bus */
  const listeners = new Map();
  NP.bus = {
    on(evt, fn) {
      if (!listeners.has(evt)) listeners.set(evt, new Set());
      listeners.get(evt).add(fn);
      return () => NP.bus.off(evt, fn);
    },
    off(evt, fn) { const s = listeners.get(evt); if (s) s.delete(fn); },
    emit(evt, data) { const s = listeners.get(evt); if (s) Array.from(s).forEach((fn) => { try { fn(data); } catch (e) { console.error('[bus]', evt, e); } }); },
  };

  /* ------------------------------------------------------------------ toasts */
  function toast(msg, opts = {}) {
    const root = $('#toasts');
    if (!root) return;
    const type = opts.type || 'info';
    const icons = { success: 'check', error: 'alert', info: 'info', music: 'music', spark: 'sparkles' };
    const el = utils.el(`<div class="toast toast-${type}">
      <div class="toast-ico">${icon(icons[type] || 'info')}</div>
      <div class="toast-body"><div class="toast-msg">${utils.esc(msg)}</div>${opts.sub ? `<div class="toast-sub">${utils.esc(opts.sub)}</div>` : ''}</div>
      ${opts.action ? `<button class="toast-action">${utils.esc(opts.action.label)}</button>` : ''}
      <div class="toast-timer"></div>
    </div>`);
    root.appendChild(el);
    requestAnimationFrame(() => el.classList.add('show'));
    let gone = false;
    const close = () => {
      if (gone) return;
      gone = true;
      el.classList.remove('show');
      setTimeout(() => el.remove(), 350);
    };
    const t = setTimeout(close, opts.duration || 3600);
    if (opts.action) {
      el.querySelector('.toast-action').addEventListener('click', () => { clearTimeout(t); try { opts.action.onClick && opts.action.onClick(); } catch (e) { console.error(e); } close(); });
    }
    el.addEventListener('click', (e) => { if (!e.target.closest('.toast-action')) close(); });
    return close;
  }
  NP.toast = toast;

  /* ------------------------------------------------------------------ modal */
  let modalStack = [];
  function modal(cfg) {
    const root = $('#modal-root');
    const wrap = document.createElement('div');
    wrap.className = 'modal-backdrop';
    const size = cfg.size ? ' modal-' + cfg.size : '';
    wrap.innerHTML = `<div class="modal${size} ${cfg.className || ''}" role="dialog" aria-modal="true" aria-label="${utils.esc(cfg.title || '')}">
      <header class="modal-head">
        <div class="modal-heading">${cfg.eyebrow ? `<div class="modal-eyebrow">${utils.esc(cfg.eyebrow)}</div>` : ''}<h2>${cfg.title || ''}</h2>${cfg.subtitle ? `<p>${cfg.subtitle}</p>` : ''}</div>
        <button class="icon-btn modal-x" aria-label="Закрыть">${icon('x')}</button>
      </header>
      <div class="modal-body">${cfg.body || ''}</div>
      ${cfg.footer ? `<footer class="modal-foot">${cfg.footer}</footer>` : ''}
    </div>`;
    root.appendChild(wrap);
    const close = () => {
      if (!wrap.isConnected) return;
      wrap.classList.remove('open');
      setTimeout(() => { wrap.remove(); modalStack = modalStack.filter((m) => m !== close); }, 280);
      if (cfg.onClose) cfg.onClose();
    };
    modalStack.push(close);
    wrap.addEventListener('click', (e) => { if (e.target === wrap) close(); });
    wrap.querySelector('.modal-x').addEventListener('click', close);
    requestAnimationFrame(() => wrap.classList.add('open'));
    if (cfg.onMount) cfg.onMount(wrap, close);
    return { wrap, close };
  }
  NP.modal = modal;
  NP.closeTopModal = () => { const f = modalStack[modalStack.length - 1]; if (f) { f(); return true; } return false; };
  /* Закрыть все открытые окна (например, при возврате заглушки плеера). */
  NP.closeAllModals = () => { modalStack.slice().reverse().forEach((f) => { try { f(); } catch (e) {} }); return true; };

  function confirmDialog({ title, text, confirm = 'Подтвердить', cancel = 'Отмена', danger = true, onConfirm }) {
    const m = modal({
      title: utils.esc(title),
      body: `<p class="confirm-text">${utils.esc(text)}</p>`,
      footer: `<button class="btn ghost modal-cancel">${utils.esc(cancel)}</button><button class="btn ${danger ? 'danger' : 'primary'} modal-ok">${utils.esc(confirm)}</button>`,
      size: 'sm',
    });
    m.wrap.querySelector('.modal-cancel').addEventListener('click', m.close);
    m.wrap.querySelector('.modal-ok').addEventListener('click', () => { m.close(); onConfirm && onConfirm(); });
    return m;
  }
  NP.confirm = confirmDialog;

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && modalStack.length) { e.preventDefault(); e.stopPropagation(); modalStack[modalStack.length - 1](); }
  }, true);

  /* ------------------------------------------------------------------ slider */
  function slider(el, opts = {}) {
    if (!el) return null;
    let value = opts.value != null ? opts.value : 0;
    let dragging = false;
    const fill = el.querySelector('.slider-fill');
    const thumb = el.querySelector('.slider-thumb');
    const tip = el.querySelector('.slider-tip');
    const buffer = el.querySelector('.slider-buffer');
    const apply = (v) => {
      value = utils.clamp(v, 0, 1);
      if (fill) fill.style.width = (value * 100) + '%';
      if (thumb) thumb.style.left = (value * 100) + '%';
      el.setAttribute('aria-valuenow', String(Math.round(value * 100)));
    };
    const valueFromEvent = (e) => {
      const r = el.getBoundingClientRect();
      const x = (e.touches ? e.touches[0].clientX : e.clientX) - r.left;
      return utils.clamp(x / r.width, 0, 1);
    };
    const onDown = (e) => {
      dragging = true;
      el.classList.add('dragging');
      try { el.setPointerCapture(e.pointerId); } catch (err) {}
      const v = valueFromEvent(e);
      apply(v);
      opts.onInput && opts.onInput(v, true);
      e.preventDefault();
    };
    const onMove = (e) => {
      if (!dragging) {
        if (tip && e.clientX != null) {
          const v = valueFromEvent(e);
          tip.textContent = opts.tip ? opts.tip(v) : '';
          tip.style.left = (v * 100) + '%';
          tip.classList.add('show');
        }
        return;
      }
      const v = valueFromEvent(e);
      apply(v);
      if (tip) { tip.textContent = opts.tip ? opts.tip(v) : ''; tip.style.left = (v * 100) + '%'; }
      opts.onInput && opts.onInput(v, false);
    };
    const onUp = () => {
      if (!dragging) return;
      dragging = false;
      el.classList.remove('dragging');
      if (tip) tip.classList.remove('show');
      opts.onChange && opts.onChange(value);
    };
    el.addEventListener('pointerdown', onDown);
    el.addEventListener('pointermove', onMove);
    el.addEventListener('pointerleave', () => { if (tip) tip.classList.remove('show'); });
    window.addEventListener('pointerup', onUp);
    apply(value);
    return {
      set(v, silent) { apply(v); if (!silent && opts.onInput) opts.onInput(value, false); },
      get() { return value; },
      setBuffer(v) { if (buffer) buffer.style.width = (utils.clamp(v, 0, 1) * 100) + '%'; },
      el,
    };
  }
  NP.slider = slider;

  NP.ripple = function (e) {
    const btn = e.target.closest('.btn, .icon-btn, .play-btn, .card-play, .track-row');
    if (!btn || btn.classList.contains('no-ripple')) return;
    const r = btn.getBoundingClientRect();
    const size = Math.max(r.width, r.height) * 1.2;
    const span = document.createElement('span');
    span.className = 'ripple-wave';
    span.style.width = span.style.height = size + 'px';
    span.style.left = (e.clientX - r.left - size / 2) + 'px';
    span.style.top = (e.clientY - r.top - size / 2) + 'px';
    btn.appendChild(span);
    setTimeout(() => span.remove(), 650);
  };
  document.addEventListener('pointerdown', NP.ripple, { passive: true });
})();
