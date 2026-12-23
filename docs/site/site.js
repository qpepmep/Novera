/* Tishora — сайт: спокойные анимации без библиотек. */
(function () {
  'use strict';
  var reduceQuery = window.matchMedia ? window.matchMedia('(prefers-reduced-motion: reduce)') : null;
  var reduced = !!(reduceQuery && reduceQuery.matches);
  var ACCENT = '154, 209, 195';

  /* ------------------------------------------------ появление блоков при скролле */
  var revealEls = [].slice.call(document.querySelectorAll('.reveal'));
  function showAll() { revealEls.forEach(function (el) { el.classList.add('in'); }); }
  if (!('IntersectionObserver' in window) || reduced) {
    showAll();
  } else {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) {
        if (en.isIntersecting) { en.target.classList.add('in'); io.unobserve(en.target); }
      });
    }, { rootMargin: '0px 0px -7% 0px', threshold: 0.08 });
    revealEls.forEach(function (el) { io.observe(el); });
  }

  /* ------------------------------------------------ шапка: тонкая линия при скролле */
  var head = document.getElementById('site-head');
  if (head) {
    var onScroll = function () { head.classList.toggle('scrolled', (window.scrollY || window.pageYOffset || 0) > 10); };
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();
  }

  /* ------------------------------------------------ визуализатор в мини-плеере */
  var canvas = document.getElementById('hero-viz');
  if (canvas && canvas.getContext) {
    var ctx = canvas.getContext('2d');
    var BARS = 64;
    var w = 0, h = 0, raf = 0, t0 = 0, onScreen = true, staticDrawn = false;

    var resize = function () {
      var rect = canvas.getBoundingClientRect();
      if (!rect.width) return;
      var dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = rect.width; h = rect.height;
      canvas.width = Math.max(1, Math.round(w * dpr));
      canvas.height = Math.max(1, Math.round(h * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      if (reduced) draw(2.2);
      staticDrawn = false;
      if (!raf && !reduced && onScreen && !document.hidden) start();
    };

    var clamp = function (v, lo, hi) { return v < lo ? lo : (v > hi ? hi : v); };

    var level = function (i, t) {
      var x = i / (BARS - 1);
      var env = Math.pow(Math.sin(Math.PI * Math.pow(x, 0.72)), 0.65) * (1 - 0.25 * x) + 0.07 * (1 - x);
      var a = 0.5 + 0.5 * Math.sin(t * 0.85 + i * 0.37);
      var b = 0.5 + 0.5 * Math.sin(t * 0.42 + i * 0.16 + 1.4);
      var c = 0.5 + 0.5 * Math.sin(t * 1.9 + i * 0.61 + 0.3);
      var pulse = 0.62 + 0.38 * Math.pow(0.5 + 0.5 * Math.sin(t * 0.95 - 0.6), 1.6);
      var dyn = 0.34 + 0.36 * a + 0.22 * b + 0.1 * c;
      return clamp(env * dyn * pulse * 1.14, 0.06, 1);
    };

    var barPath = function (x, y, bw, bh, r) {
      ctx.beginPath();
      if (ctx.roundRect) {
        ctx.roundRect(x, y, bw, bh, [r, r, 1.5, 1.5]);
        return;
      }
      r = Math.min(r, bw / 2, bh / 2);
      ctx.moveTo(x, y + bh);
      ctx.lineTo(x, y + r);
      ctx.quadraticCurveTo(x, y, x + r, y);
      ctx.lineTo(x + bw - r, y);
      ctx.quadraticCurveTo(x + bw, y, x + bw, y + r);
      ctx.lineTo(x + bw, y + bh);
      ctx.closePath();
    };

    var draw = function (t) {
      if (!w || !h) return;
      ctx.clearRect(0, 0, w, h);
      var padX = 1;
      var gap = w > 420 ? 3 : (w > 280 ? 2.4 : 1.8);
      var bw = Math.max(1.4, (w - padX * 2 - gap * (BARS - 1)) / BARS);
      var baseY = h - 5, maxH = h - 12;
      var radius = Math.min(bw / 2, 2.6);
      for (var i = 0; i < BARS; i++) {
        var lv = level(i, t);
        var bh = Math.max(3, maxH * lv);
        var x = padX + i * (bw + gap);
        var fade = 1 - 0.42 * (i / (BARS - 1));
        ctx.fillStyle = 'rgba(' + ACCENT + ', ' + (0.3 + 0.56 * lv * fade).toFixed(3) + ')';
        barPath(x, baseY - bh, bw, bh, radius);
        ctx.fill();
      }
      ctx.fillStyle = 'rgba(255, 255, 255, 0.06)';
      ctx.fillRect(padX, h - 2, w - padX * 2, 1);
    };

    var loop = function (now) {
      raf = 0;
      if (reduced || !onScreen || document.hidden) return;
      if (!t0) t0 = now;
      draw(((now - t0) / 1000) % 3600);
      raf = requestAnimationFrame(loop);
    };

    var start = function () {
      if (reduced) { if (!staticDrawn) { draw(2.2); staticDrawn = true; } return; }
      if (!raf && onScreen && !document.hidden) raf = requestAnimationFrame(loop);
    };
    var stop = function () { if (raf) { cancelAnimationFrame(raf); raf = 0; } };

    resize();
    window.addEventListener('resize', function () { stop(); resize(); });
    if ('ResizeObserver' in window) {
      var lastW = canvas.clientWidth;
      new ResizeObserver(function () {
        var cw = canvas.clientWidth;
        if (cw === lastW) return;
        lastW = cw; stop(); resize();
      }).observe(canvas);
    }
    if ('IntersectionObserver' in window) {
      new IntersectionObserver(function (entries) {
        onScreen = entries[0].isIntersecting;
        if (onScreen) start(); else stop();
      }, { threshold: 0.05 }).observe(canvas);
    }
    document.addEventListener('visibilitychange', function () { if (document.hidden) stop(); else start(); });
    start();

    if (reduceQuery && reduceQuery.addEventListener) {
      reduceQuery.addEventListener('change', function (e) {
        reduced = e.matches;
        if (reduced) { stop(); showAll(); staticDrawn = false; start(); }
        else { stop(); t0 = 0; start(); }
      });
    }
  }

  /* ------------------------------------------------ мини-прогресс в hero (декоративный) */
  var bar = document.getElementById('hero-progress');
  var timeEl = document.getElementById('hero-time');
  if (bar && timeEl) {
    var TOTAL = 117, pos = 42;
    var paint = function () {
      var m = Math.floor(pos / 60), s = pos % 60;
      bar.style.width = Math.max(4, Math.round(pos / TOTAL * 1000) / 10) + '%';
      timeEl.textContent = m + ':' + (s < 10 ? '0' + s : s);
    };
    paint();
    var heroOnScreen = true;
    var heroBox = bar.closest('.hero');
    if (heroBox && 'IntersectionObserver' in window) {
      new IntersectionObserver(function (entries) { heroOnScreen = entries[0].isIntersecting; }, { threshold: 0.01 }).observe(heroBox);
    }
    if (!reduced) {
      setInterval(function () {
        if (document.hidden || !heroOnScreen) return;
        pos = (pos + 1) % (TOTAL + 1);
        paint();
      }, 1000);
    }
  }
})();
