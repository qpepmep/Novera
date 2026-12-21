/* Novera visualizer: four calm canvas modes driven by the analyser with a lively fallback for remote streams */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  /* Старые режимы (bars / wave / orbit / rings / ribbon) удалены целиком.
     Новый набор: «Столбцы», «Горизонт», «Точки», «Зеркало» + «Выкл». */
  const MODES = [
    { id: 'columns', name: 'Столбцы', icon: 'sliders' },
    { id: 'horizon', name: 'Горизонт', icon: 'wave' },
    { id: 'dots', name: 'Точки', icon: 'grid' },
    { id: 'mirror', name: 'Зеркало', icon: 'radio' },
    { id: 'off', name: 'Выкл', icon: 'minus' },
  ];
  const DEFAULT_MODE = 'columns';
  const BANDS = 64;
  const IDS = MODES.map((m) => m.id);
  const TAU = Math.PI * 2;

  function seedFrom(text) {
    let h = 2166136261;
    const s = String(text || 'novera');
    for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); }
    return ((h >>> 0) % 1000) / 1000 * TAU;
  }

  function clamp01(v) { return v < 0 ? 0 : (v > 1 ? 1 : v); }

  function Visualizer(canvas) {
    this.canvas = canvas || null;
    this.ctx = canvas ? canvas.getContext('2d') : null;
    this.mode = DEFAULT_MODE;
    this.raf = 0;
    this.running = false;
    this.t = 0;
    this.freq = new Uint8Array(1024);
    this.time = new Uint8Array(2048);
    this.smooth = new Float32Array(BANDS);
    this.target = new Float32Array(BANDS);
    this.dpr = 1;
    this.w = 0;
    this.h = 0;
    this.palette = ['#9ad1c3', '#6f9f95', '#9ad1c3'];
    this._palTheme = null;
    this.playing = false;
    this.real = false;
    this.seed = seedFrom('novera');
    this.resize();
    const self = this;
    window.addEventListener('resize', () => self.resize());
    if (window.ResizeObserver && this.canvas) {
      try { this._ro = new ResizeObserver(() => self.resize()); this._ro.observe(this.canvas); } catch (e) {}
    }
    if (NP.bus && NP.bus.on) {
      NP.bus.on('player:state', function () { self.syncPlaying(); });
      NP.bus.on('player:track', function (tr) { if (tr) self.setTrack(tr); });
    }
    this.syncPlaying();
    if (NP.player && NP.player.current) this.setTrack(NP.player.current());
  }

  Visualizer.prototype.syncPlaying = function () {
    this.playing = !!(NP.player && NP.player.state && NP.player.state.playing);
  };

  Visualizer.prototype.setTrack = function (track) {
    if (!track) { this.seed = seedFrom('novera'); return; }
    this.seed = seedFrom((track.id || '') + ':' + (track.artist || '') + ':' + (track.title || ''));
  };

  Visualizer.prototype.resize = function () {
    if (!this.canvas || !this.ctx) return;
    const r = this.canvas.getBoundingClientRect();
    const w = Math.max(1, Math.floor(r.width));
    const h = Math.max(1, Math.floor(r.height));
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    if (w === this.w && h === this.h && dpr === this.dpr && this.canvas.width) return;
    this.dpr = dpr;
    this.w = w;
    this.h = h;
    this.canvas.width = Math.floor(w * dpr);
    this.canvas.height = Math.floor(h * dpr);
    this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    if (this.mode !== 'off') this.draw();
  };

  Visualizer.prototype.readPalette = function () {
    try {
      const theme = document.documentElement.dataset.theme || '';
      if (this._palTheme === theme && this.palette[0]) return;
      const cs = getComputedStyle(document.documentElement);
      const a = cs.getPropertyValue('--accent').trim();
      const b = cs.getPropertyValue('--accent-2').trim();
      const c = cs.getPropertyValue('--accent-3').trim();
      this.palette = [a || '#9ad1c3', b || a || '#9ad1c3', c || a || '#9ad1c3'];
      this._palTheme = theme;
    } catch (e) {}
  };

  Visualizer.prototype.setMode = function (mode) {
    this.mode = IDS.indexOf(mode) >= 0 ? mode : DEFAULT_MODE;
    if (this.mode === 'off') {
      this.stop();
      this.clear();
      return;
    }
    this.resize();
    this.start();
  };

  Visualizer.prototype.start = function () {
    if (this.running || !this.ctx) return;
    this.running = true;
    const self = this;
    let last = performance.now();
    const loop = (now) => {
      if (!self.running) return;
      const dt = Math.min(50, Math.max(0, now - last));
      last = now;
      self.syncPlaying();
      /* В паузе движение едва заметно, при воспроизведении — в полную силу. */
      self.t += (dt / 1000) * (self.playing ? 1 : 0.3);
      if (self.mode !== 'off' && self.w > 8 && self.h > 8) self.draw();
      self.raf = requestAnimationFrame(loop);
    };
    this.raf = requestAnimationFrame(loop);
  };

  Visualizer.prototype.stop = function () {
    this.running = false;
    if (this.raf) cancelAnimationFrame(this.raf);
    this.raf = 0;
  };

  Visualizer.prototype.clear = function () {
    if (!this.ctx) return;
    this.ctx.clearRect(0, 0, this.w, this.h);
  };

  /* Живые данные анализатора для локальных/демо-треков (Web Audio, same-origin);
     для удалённых потоков (Яндекс, VK, SoundCloud, Spotify-превью) — синтетическая
     спектральная картина, которая реагирует на воспроизведение и меняется от трека к треку. */
  Visualizer.prototype.sample = function () {
    const audio = NP.audio;
    let real = false;
    if (audio && audio.spectrumData) {
      real = audio.spectrumData(this.freq);
      if (real && audio.waveData) audio.waveData(this.time);
    }
    this.real = real;
    const out = this.target;
    if (real) {
      for (let i = 0; i < BANDS; i++) {
        const x = i / BANDS;
        const lo = Math.floor(Math.pow(x, 1.85) * 400) + 2;
        const hi = Math.max(lo + 1, Math.floor(Math.pow((i + 1) / BANDS, 1.85) * 400) + 2);
        let m = 0;
        for (let k = lo; k < hi && k < this.freq.length; k++) { if (this.freq[k] > m) m = this.freq[k]; }
        const v = m / 255;
        out[i] = clamp01(Math.pow(v, 0.8) * (1.1 + (1 - x) * 0.42));
      }
    } else {
      const p = this.t;
      const s = this.seed;
      const on = this.playing ? 1 : 0.16;
      const beat = 0.62 + 0.38 * Math.pow(0.5 + 0.5 * Math.sin(p * 3.1 + s), 2.2);
      for (let i = 0; i < BANDS; i++) {
        const x = i / BANDS;
        const weight = Math.pow(1 - x, 1.15) * 0.82 + 0.18 * Math.exp(-Math.pow((x - 0.42) / 0.2, 2));
        const w1 = 0.5 + 0.5 * Math.sin(p * (2.3 + (i % 9) * 0.27) + s * 3.1 + i * 0.61);
        const w2 = 0.5 + 0.5 * Math.sin(p * (0.9 + (i % 5) * 0.14) + i * 0.23 - s);
        const w3 = 0.5 + 0.5 * Math.sin(p * 5.4 + i * 0.9 + s * 2.0);
        const shape = 0.5 * w1 + 0.32 * w2 + 0.18 * w3;
        out[i] = clamp01(weight * shape * beat * on * 1.12);
      }
    }
    const sm = this.smooth;
    for (let i = 0; i < BANDS; i++) {
      const target = out[i];
      const cur = sm[i];
      const k = target > cur ? (real ? 0.55 : 0.34) : 0.1;
      sm[i] = cur + (target - cur) * k;
    }
    return sm;
  };

  Visualizer.prototype.roundRect = function (x, y, w, h, r) {
    const ctx = this.ctx;
    ctx.beginPath();
    if (ctx.roundRect) { ctx.roundRect(x, y, w, h, r); return; }
    const first = Array.isArray(r) ? r[0] : r;
    const rr = Math.min(first || 0, w / 2, h / 2);
    ctx.moveTo(x + rr, y);
    ctx.arcTo(x + w, y, x + w, y + h, rr);
    ctx.arcTo(x + w, y + h, x, y + h, rr);
    ctx.arcTo(x, y + h, x, y, rr);
    ctx.arcTo(x, y, x + w, y, rr);
    ctx.closePath();
  };

  Visualizer.prototype.draw = function () {
    const ctx = this.ctx, w = this.w, h = this.h;
    if (!ctx || w < 8 || h < 8) return;
    this.readPalette();
    ctx.clearRect(0, 0, w, h);
    const d = this.sample();
    const pal = this.palette;
    ctx.save();

    if (this.mode === 'columns') {
      const n = BANDS;
      const gap = Math.max(1.5, (w / n) * 0.42);
      const bw = Math.max(1, (w - gap * (n - 1)) / n);
      const base = h - 1.5;
      ctx.fillStyle = pal[0];
      ctx.globalAlpha = 0.16;
      ctx.fillRect(0, base, w, 1);
      for (let i = 0; i < n; i++) {
        const v = d[i];
        const bh = Math.max(1.5, Math.pow(v, 0.86) * (h - 7));
        const x = i * (bw + gap);
        const r = Math.min(bw / 2, 2.6);
        ctx.globalAlpha = 0.42 + 0.58 * Math.min(1, v * 1.45);
        this.roundRect(x, base - bh, bw, bh, [r, r, 0, 0]);
        ctx.fill();
      }
    } else if (this.mode === 'horizon') {
      const base = h - 3;
      const top = 5;
      const n = 44;
      const pts = [];
      for (let k = 0; k <= n; k++) {
        const idx = Math.min(BANDS - 1, Math.floor((k / n) * (BANDS - 1)));
        const v = Math.min(1, d[idx] * 1.18);
        pts.push([(k / n) * w, base - v * (base - top)]);
      }
      const trace = () => {
        ctx.beginPath();
        ctx.moveTo(pts[0][0], pts[0][1]);
        for (let i = 1; i < pts.length - 1; i++) {
          const mx = (pts[i][0] + pts[i + 1][0]) / 2;
          const my = (pts[i][1] + pts[i + 1][1]) / 2;
          ctx.quadraticCurveTo(pts[i][0], pts[i][1], mx, my);
        }
        const l = pts[pts.length - 1];
        ctx.lineTo(l[0], l[1]);
      };
      const g = ctx.createLinearGradient(0, top, 0, base);
      g.addColorStop(0, pal[1]);
      g.addColorStop(1, pal[0]);
      trace();
      ctx.lineTo(w, base);
      ctx.lineTo(0, base);
      ctx.closePath();
      ctx.globalAlpha = 0.24;
      ctx.fillStyle = g;
      ctx.fill();
      trace();
      ctx.globalAlpha = 0.92;
      ctx.strokeStyle = pal[0];
      ctx.lineWidth = 1.6;
      ctx.lineJoin = 'round';
      ctx.lineCap = 'round';
      ctx.stroke();
      ctx.globalAlpha = 0.14;
      ctx.fillStyle = pal[0];
      ctx.fillRect(0, base, w, 1);
    } else if (this.mode === 'dots') {
      const cols = 40, rows = 4;
      const pad = 2;
      const stepX = (w - pad * 2) / (cols - 1);
      const rowGap = Math.min(12, (h - 10) / rows);
      const cy = h / 2;
      const maxR = Math.min(stepX, rowGap) * 0.34;
      for (let c = 0; c < cols; c++) {
        const idx = Math.min(BANDS - 1, Math.floor((c / cols) * BANDS));
        const v = Math.min(1, d[idx] * 1.16);
        const x = pad + c * stepX;
        for (let r = 0; r < rows; r++) {
          const level = (r + 1) / rows;
          const lit = clamp01((v - (level - 0.2)) / 0.36);
          const y = cy + ((rows - 1) / 2 - r) * rowGap;
          const rad = 1.05 + lit * maxR;
          ctx.globalAlpha = 0.16 + lit * 0.8;
          ctx.fillStyle = lit > 0.82 ? pal[1] : pal[0];
          ctx.beginPath();
          ctx.arc(x, y, rad, 0, TAU);
          ctx.fill();
        }
      }
    } else if (this.mode === 'mirror') {
      const n = 60;
      const gap = Math.max(1, (w / n) * 0.46);
      const bw = Math.max(1, (w - gap * (n - 1)) / n);
      const cy = h / 2;
      ctx.globalAlpha = 0.14;
      ctx.fillStyle = pal[0];
      ctx.fillRect(0, cy - 0.5, w, 1);
      for (let i = 0; i < n; i++) {
        const idx = Math.min(BANDS - 1, Math.floor((i / n) * BANDS));
        const v = Math.min(1, Math.pow(d[idx], 0.9) * 1.05);
        const half = Math.max(1, v * (h / 2 - 4));
        const x = i * (bw + gap);
        const r = Math.min(bw / 2, 2.6);
        ctx.fillStyle = pal[0];
        ctx.globalAlpha = 0.4 + 0.55 * Math.min(1, v * 1.5);
        this.roundRect(x, cy - 1.4 - half, bw, half, [r, r, 0, 0]);
        ctx.fill();
        ctx.fillStyle = pal[1];
        ctx.globalAlpha = 0.22 + 0.4 * Math.min(1, v * 1.5);
        this.roundRect(x, cy + 1.4, bw, half, [0, 0, r, r]);
        ctx.fill();
      }
    }
    ctx.restore();
  };

  NP.visualizer = {
    Visualizer,
    MODES,
    DEFAULT_MODE,
    isMode(id) { return IDS.indexOf(id) >= 0; },
  };
})();
