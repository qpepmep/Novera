/* Tishora — интерактив лендинга: релизы, окно скачивания, галерея, меню. */
(function () {
  'use strict';

  var $ = function (sel, root) { return (root || document).querySelector(sel); };
  var $$ = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };
  var reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  /* ---------- форматирование ---------- */

  var sizeFmt = new Intl.NumberFormat('ru-RU', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  var bytesFmt = new Intl.NumberFormat('ru-RU');

  function fmtSize(bytes) {
    if (typeof bytes !== 'number' || !isFinite(bytes) || bytes <= 0) return '';
    if (bytes < 1048576) {
      var kb = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 0 }).format(bytes / 1024);
      return kb + ' КБ';
    }
    return sizeFmt.format(bytes / 1048576) + ' МБ';
  }

  function fmtBytes(bytes) {
    return bytesFmt.format(bytes) + ' байт';
  }

  function esc(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, function (ch) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[ch];
    });
  }

  /* ---------- иконки ---------- */

  var ICON_DL = '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v11"/><path d="m7 11 5 5 5-5"/><path d="M5 20h14"/></svg>';
  var ICON_CHEV = '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>';
  var ICON_WIN = '<svg viewBox="0 0 24 24" width="13" height="13" fill="currentColor" aria-hidden="true"><path d="M3 5.6 10.4 4.5v7H3V5.6Zm8.4-1.2L21 3.1v8.4h-9.6V4.4ZM3 12.5h7.4v7L3 18.4v-5.9Zm8.4 0H21V21l-9.6-1.4v-7.1Z"/></svg>';
  var ICON_ANDROID = '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 11a7 7 0 0 1 14 0v1H5v-1Z"/><path d="m7 5 1.8 2.4M17 5l-1.8 2.4"/><rect x="7" y="15" width="10" height="5" rx="1.6"/></svg>';

  function platformLabel(platform) {
    if (platform === 'windows') return 'Windows';
    if (platform === 'android') return 'Android';
    return '';
  }

  function platformIcon(platform) {
    if (platform === 'windows') return ICON_WIN;
    if (platform === 'android') return ICON_ANDROID;
    return '';
  }

  function platformSummary(assets) {
    var set = {};
    (assets || []).forEach(function (a) { if (a && a.platform) set[a.platform] = true; });
    if (set.windows && set.android) return 'Windows и Android';
    if (set.windows) return 'Windows';
    if (set.android) return 'Android';
    return '';
  }

  /* ---------- релизы ---------- */

  function assetChip(asset) {
    var label = platformLabel(asset.platform);
    return '<span class="rel-chip" title="' + esc(asset.name + ' · ' + fmtBytes(asset.size)) + '">' +
      platformIcon(asset.platform) +
      (label ? esc(label) + ' · ' : '') +
      '<b>' + esc(fmtSize(asset.size)) + '</b></span>';
  }

  function releaseMarkup(rel) {
    var isLatest = !!rel.latest;
    var cls = ['release', 'glass'];
    if (isLatest) cls.push('is-latest');
    if (rel.prerelease) cls.push('is-prerelease');

    var meta = [rel.dateLabel || rel.date || ''];
    if (rel.former) meta.push('бывшая ' + rel.former);
    var plats = platformSummary(rel.assets);
    if (plats) meta.push(plats);

    var chips = (rel.assets || []).map(assetChip).join('');
    var highlights = rel.highlights || [];
    var notes = highlights.length
      ? '<ul class="release-notes">' + highlights.map(function (h) { return '<li>' + esc(h) + '</li>'; }).join('') + '</ul>'
      : '';

    var actions = '';
    if (isLatest) {
      actions += '<button class="btn btn-primary btn-sm" type="button" data-download>' + ICON_DL + ' Скачать ' + esc(rel.label || rel.version) + '</button>';
      actions += '<a class="btn btn-glass btn-sm" href="' + esc(rel.url) + '" target="_blank" rel="noopener">Релиз на GitHub ↗</a>';
    } else {
      (rel.assets || []).forEach(function (asset) {
        actions += '<a class="btn btn-glass btn-sm" href="' + esc(asset.url) + '" target="_blank" rel="noopener">' +
          ICON_DL + ' Скачать ' + esc(asset.name) + ' · ' + esc(fmtSize(asset.size)) + '</a>';
      });
      if (notes) {
        actions += '<button class="rel-toggle" type="button" aria-expanded="false"><span>Подробнее</span>' + ICON_CHEV + '</button>';
      }
      actions += '<a class="rel-link" href="' + esc(rel.url) + '" target="_blank" rel="noopener">Релиз на GitHub ↗</a>';
    }

    return '<article class="' + cls.join(' ') + '">' +
      '<div class="release-head">' +
        '<div class="rel-ver"><span class="rel-badge">' + esc(rel.label || rel.version) + '</span>' +
          (isLatest ? '<span class="rel-current">Актуальная версия</span>' : '') + '</div>' +
        '<div class="rel-title-wrap"><h3>' + esc(rel.name) + '</h3><p class="rel-meta">' + esc(meta.filter(Boolean).join(' · ')) + '</p></div>' +
        (chips ? '<div class="rel-assets">' + chips + '</div>' : '') +
      '</div>' +
      (rel.summary ? '<p class="release-summary">' + esc(rel.summary) + '</p>' : '') +
      notes +
      '<div class="release-actions">' + actions + '</div>' +
    '</article>';
  }

  function renderReleases(data) {
    var list = $('#release-list');
    if (!list || !data || !Array.isArray(data.releases)) return;
    var stable = data.releases.filter(function (r) { return !r.prerelease; });
    var pre = data.releases.filter(function (r) { return r.prerelease; });
    var html = stable.map(releaseMarkup).join('');
    if (pre.length) {
      html += '<div class="release-group-title">Ранние бета-выпуски</div>' + pre.map(releaseMarkup).join('');
    }
    list.innerHTML = html;
  }

  function applyData(data) {
    if (!data || !Array.isArray(data.releases) || !data.releases.length) return;
    renderReleases(data);

    var latest = data.releases.filter(function (r) { return r.latest; })[0] || data.releases[0];
    var version = latest.label || latest.version;

    $$('[data-ver]').forEach(function (el) { el.textContent = version; });
    $$('[data-dl-date]').forEach(function (el) { el.textContent = latest.dateLabel || ''; });
    $$('[data-release-link]').forEach(function (el) { if (latest.url) el.href = latest.url; });
    var lv = $('#latest-version');
    if (lv) lv.textContent = version;

    (latest.assets || []).forEach(function (asset) {
      var opt = $('.dl-option[data-platform="' + asset.platform + '"]');
      if (opt) {
        opt.href = asset.url;
        var sizeEl = $('[data-size]', opt);
        if (sizeEl) {
          sizeEl.textContent = fmtSize(asset.size);
          sizeEl.title = fmtBytes(asset.size);
        }
        var fileEl = $('[data-file]', opt);
        if (fileEl) fileEl.textContent = asset.name;
      }
      $$('[data-size-inline="' + asset.platform + '"]').forEach(function (el) {
        el.textContent = fmtSize(asset.size);
        el.title = fmtBytes(asset.size);
      });
      var hashEl = $('[data-hash="' + asset.platform + '"]');
      if (hashEl) {
        hashEl.textContent = asset.sha256 || '—';
        var labelEl = hashEl.parentElement ? hashEl.parentElement.querySelector('b') : null;
        if (labelEl) labelEl.textContent = asset.name + ' · ' + fmtSize(asset.size);
      }
    });
  }

  /* ---------- окна (dialog) ---------- */

  function syncModalState() {
    document.body.classList.toggle('modal-open', !!$('dialog[open]'));
  }

  function openDownload(hint) {
    var dlg = $('#download-modal');
    if (!dlg) return;
    if (typeof dlg.showModal !== 'function') {
      var fallback = $('.dl-option[data-platform="' + (hint || 'windows') + '"]');
      if (fallback) window.location.href = fallback.href;
      return;
    }
    if (!dlg.open) dlg.showModal();
    document.body.classList.add('modal-open');

    var target = hint ? $('.dl-option[data-platform="' + hint + '"]', dlg) : null;
    if (target) {
      target.classList.add('is-hint');
      window.setTimeout(function () { target.classList.remove('is-hint'); }, 1800);
      try { target.focus({ preventScroll: true }); } catch (err) { target.focus(); }
    }
  }

  function openLightbox(btn) {
    var dlg = $('#lightbox');
    var img = $('#lightbox-img');
    var cap = $('#lightbox-cap');
    if (!dlg || !img) return;
    var src = btn.getAttribute('data-src');
    var inner = btn.querySelector('img');
    if (!src) return;
    img.src = src;
    img.alt = inner ? inner.alt : '';
    if (cap) cap.textContent = btn.getAttribute('data-caption') || '';
    if (typeof dlg.showModal === 'function') {
      if (!dlg.open) dlg.showModal();
      document.body.classList.add('modal-open');
    } else {
      window.open(src, '_blank', 'noopener');
    }
  }

  $$('dialog').forEach(function (dlg) {
    dlg.addEventListener('close', syncModalState);
    dlg.addEventListener('cancel', function () { window.setTimeout(syncModalState, 0); });
    dlg.addEventListener('click', function (e) {
      if (e.target === dlg) dlg.close();
    });
  });

  /* ---------- делегированные клики ---------- */

  document.addEventListener('click', function (e) {
    var t = e.target;
    if (!t || !t.closest) return;

    var dl = t.closest('[data-download]');
    if (dl) {
      e.preventDefault();
      openDownload(dl.getAttribute('data-platform-hint'));
      return;
    }

    var toggle = t.closest('.rel-toggle');
    if (toggle) {
      var rel = toggle.closest('.release');
      if (!rel) return;
      var open = rel.classList.toggle('is-open');
      toggle.setAttribute('aria-expanded', String(open));
      var label = toggle.querySelector('span');
      if (label) label.textContent = open ? 'Свернуть' : 'Подробнее';
      return;
    }

    var lb = t.closest('[data-lightbox]');
    if (lb) {
      e.preventDefault();
      openLightbox(lb);
      return;
    }

    var closer = t.closest('[data-close-dialog]');
    if (closer) {
      var dlg = closer.closest('dialog');
      if (dlg) dlg.close();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key !== 'Escape') return;
    var openDlg = $('dialog[open]');
    if (openDlg) {
      openDlg.close();
      return;
    }
    var nav = $('#nav');
    var toggle = $('.nav-toggle');
    if (nav && toggle && nav.classList.contains('open')) {
      nav.classList.remove('open');
      toggle.setAttribute('aria-expanded', 'false');
      toggle.setAttribute('aria-label', 'Открыть меню');
      toggle.focus();
    }
  });

  /* ---------- шапка и мобильное меню ---------- */

  var header = $('.site-header');
  function onScroll() {
    if (header) header.classList.toggle('scrolled', window.scrollY > 14);
  }
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  (function initNav() {
    var nav = $('#nav');
    var toggle = $('.nav-toggle');
    if (!nav || !toggle) return;
    function setOpen(open) {
      nav.classList.toggle('open', open);
      toggle.setAttribute('aria-expanded', String(open));
      toggle.setAttribute('aria-label', open ? 'Закрыть меню' : 'Открыть меню');
    }
    toggle.addEventListener('click', function () {
      setOpen(!nav.classList.contains('open'));
    });
    nav.addEventListener('click', function (e) {
      if (e.target.closest('a')) setOpen(false);
    });
    document.addEventListener('click', function (e) {
      if (nav.classList.contains('open') && e.target.closest && !e.target.closest('.header-inner')) setOpen(false);
    });
    window.addEventListener('resize', function () {
      if (window.innerWidth > 960) setOpen(false);
    });
  })();

  /* ---------- вкладки галереи ---------- */

  (function initTabs() {
    var tabs = $$('.tab');
    if (!tabs.length) return;
    function select(tab) {
      tabs.forEach(function (t) {
        var on = t === tab;
        t.setAttribute('aria-selected', String(on));
        t.tabIndex = on ? 0 : -1;
        var panel = document.getElementById(t.getAttribute('aria-controls'));
        if (panel) panel.hidden = !on;
      });
    }
    tabs.forEach(function (tab, index) {
      tab.addEventListener('click', function () { select(tab); });
      tab.addEventListener('keydown', function (e) {
        if (['ArrowRight', 'ArrowLeft', 'Home', 'End'].indexOf(e.key) === -1) return;
        e.preventDefault();
        var next = index;
        if (e.key === 'ArrowRight') next = (index + 1) % tabs.length;
        if (e.key === 'ArrowLeft') next = (index - 1 + tabs.length) % tabs.length;
        if (e.key === 'Home') next = 0;
        if (e.key === 'End') next = tabs.length - 1;
        tabs[next].focus();
        select(tabs[next]);
      });
    });
  })();

  /* ---------- появление блоков при прокрутке ---------- */

  (function initReveal() {
    var items = $$('.reveal');
    if (!items.length) return;
    if (reduceMotion || !('IntersectionObserver' in window)) {
      items.forEach(function (el) { el.classList.add('in'); });
      return;
    }
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.classList.add('in');
          io.unobserve(entry.target);
        }
      });
    }, { rootMargin: '0px 0px -6% 0px', threshold: 0.06 });
    items.forEach(function (el) { io.observe(el); });
  })();

  /* ---------- блик, следующий за курсором ---------- */

  (function initGlassGlow() {
    if (reduceMotion) return;
    if (!window.matchMedia('(hover: hover) and (pointer: fine)').matches) return;
    var raf = 0;
    var last = null;
    document.addEventListener('pointermove', function (e) {
      var el = e.target && e.target.closest ? e.target.closest('.glass') : null;
      if (!el) return;
      last = { el: el, x: e.clientX, y: e.clientY };
      if (raf) return;
      raf = window.requestAnimationFrame(function () {
        raf = 0;
        if (!last) return;
        var r = last.el.getBoundingClientRect();
        if (!r.width || !r.height) return;
        last.el.style.setProperty('--mx', ((last.x - r.left) / r.width * 100).toFixed(1) + '%');
        last.el.style.setProperty('--my', ((last.y - r.top) / r.height * 100).toFixed(1) + '%');
      });
    }, { passive: true });
  })();

  /* ---------- данные о релизах ---------- */

  if (window.TISHORA_RELEASES) applyData(window.TISHORA_RELEASES);

  if (location.protocol === 'http:' || location.protocol === 'https:') {
    fetch('releases.json', { cache: 'no-store' })
      .then(function (res) { return res.ok ? res.json() : null; })
      .then(function (json) { if (json) applyData(json); })
      .catch(function () { /* остаёмся на встроенной копии данных */ });
  }
})();
