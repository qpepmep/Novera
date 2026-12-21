/* Novera visualizer: canvas spectrum modes with graceful fallback */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  const MODES = [
    { id: 'bars', name: 'Спектр', icon: 'sliders' },
    { id: 'wave', name: 'Волна', icon: 'wave' },
    { id: 'orbit', name: 'Орбита', icon: 'disc' },
    { id: 'rings', name: 'Кольца', icon: 'radio' },
    { id: 'ribbon', name: 'Лента', icon: 'sparkles' },
    { id: 'off', name: 'Выкл', icon: 'minus' },
  ];

  function Visualizer(canvas) {
    this.canvas = canvas;
    this.ctx = canvas ? canvas.getContext('2d') : null;
    this.mode = 'bars';
    this.raf = 0;
    this.running = false;
    this.t = 0;
    this.freq = new Uint8Array(1024);
    this.time = new Uint8Array(2048);
    this.smooth = new Float32Array(96);
    this.dpr = 1;
    this.w = 0;
    this.h = 0;
    this.palette = ['#3ef0c2', '#38bdf8', '#8b5cf6'];
    this.playing = false;
    this.last = 0;
    this.resize();
    const self = this;
    window.addEventListener('resize', () => self.resize());
  }

  Visualizer.prototype.resize = function () {
    if (!this.canvas) return;
    const r = this.canvas.getBoundingClientRect();
    this.dpr = Math.min(2, window.devicePixelRatio || 1);
    this.w = Math.max(1, Math.floor(r.width));
    this.h = Math.max(1, Math.floor(r.height));
    this.canvas.width = Math.floor(this.w * this.dpr);
    this.canvas.height = Math.floor(this.h * this.dpr);
    this.ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
  };

  Visualizer.prototype.readPalette = function () {
    try {
      const cs = getComputedStyle(document.documentElement);
      const a = cs.getPropertyValue('--accent').trim();
      const b = cs.getPropertyValue('--accent-2').trim();
      const c = cs.getPropertyValue('--accent-3').trim();
      if (a && b) this.palette = [a, b, c || a];
    } catch (e) {}
  };

  Visualizer.prototype.setMode = function (mode) {
    this.mode = mode || 'bars';
    if (this.mode === 'off') this.clear();
    else this.start();
  };

  Visualizer.prototype.start = function () {
    if (this.running || !this.ctx) return;
    this.running = true;
    const self = this;
    let last = performance.now();
    const loop = (now) => {
      if (!self.running) return;
      const dt = Math.min(50, now - last);
      last = now;
      if (self.mode !== 'off') {
        self.t += dt / 1000;
        self.draw();
      }
      self.raf = requestAnimationFrame(loop);
    };
    this.raf = requestAnimationFrame(loop);
  };

  Visualizer.prototype.stop = function () {
    this.running = false;
    cancelAnimationFrame(this.raf);
  };

  Visualizer.prototype.clear = function () {
    if (!this.ctx) return;
    this.ctx.clearRect(0, 0, this.w, this.h);
  };

  Visualizer.prototype.data = function () {
    const audio = NP.audio;
    let real = false;
    if (audio && audio.spectrumData) {
      real = audio.spectrumData(this.freq);
      if (real) audio.waveData(this.time);
    }
    const n = 64;
    const out = new Float32Array(n);
    if (real) {
      for (let i = 0; i < n; i++) {
        const idx = Math.floor(Math.pow(i / n, 1.6) * 420) + 2;
        let v = this.freq[idx] / 255;
        out[i] = v;
      }
    } else {
      const p = this.t;
      const active = this.playing ? 1 : 0.22;
      for (let i = 0; i < n; i++) {
        const x = i / n;
        const base = Math.pow(1 - x, 1.4);
        const wob = 0.55 + 0.45 * Math.sin(p * 2.1 + i * 0.55) * Math.sin(p * 1.3 + i * 0.21);
        out[i] = Math.max(0, base * wob * active * 0.85);
      }
    }
    for (let i = 0; i < n; i++) {
      const target = out[i];
      this.smooth[i] += (target - this.smooth[i]) * (target > this.smooth[i] ? 0.5 : 0.12);
    }
    return this.smooth;
  };

  Visualizer.prototype.gradient = function (y0, y1) {
    const g = this.ctx.createLinearGradient(0, y0 || 0, 0, y1 || this.h);
    g.addColorStop(0, this.palette[0]);
    g.addColorStop(0.55, this.palette[1]);
    g.addColorStop(1, this.palette[2] || this.palette[1]);
    return g;
  };

  Visualizer.prototype.draw = function () {
    const ctx = this.ctx, w = this.w, h = this.h;
    this.readPalette();
    ctx.clearRect(0, 0, w, h);
    if (w < 8 || h < 8) return;
    const d = this.data();
    const n = d.length;
    ctx.save();
    if (this.mode === 'bars') {
      const gap = Math.max(1, w / n * 0.28);
      const bw = Math.max(0.5, (w - gap * (n - 1)) / n);
      ctx.fillStyle = this.gradient(h, h * 0.1);
      for (let i = 0; i < n; i++) {
        const v = Math.max(0.012, d[i]);
        const bh = v * h * 0.92;
        const x = i * (bw + gap);
        const r = Math.max(0, Math.min(bw / 2, 3));
        ctx.beginPath();
        ctx.roundRect(x, h - bh, bw, bh, [r, r, 0, 0]);
        ctx.fill();
        ctx.globalAlpha = 0.16;
        ctx.fillRect(x, h - 2, bw, 2);
        ctx.globalAlpha = 1;
      }
    } else if (this.mode === 'wave') {
      ctx.lineWidth = Math.max(1.4, w / 340);
      ctx.strokeStyle = this.gradient(h * 0.2, h * 0.9);
      ctx.beginPath();
      const mid = h / 2;
      const audio = NP.audio;
      const useReal = audio && audio.analyser && this.time && this.time.length;
      for (let x = 0; x <= w; x += 2) {
        const p = x / w;
        let amp;
        if (useReal) amp = (this.time[Math.floor(p * this.time.length)] - 128) / 128;
        else amp = Math.sin(p * 22 + this.t * 5) * 0.5 * Math.sin(p * 6 + this.t) * (this.playing ? 1 : 0.2);
        const env = Math.sin(p * Math.PI);
        const y = mid + amp * env * h * 0.42;
        if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.stroke();
      ctx.globalAlpha = 0.24;
      ctx.lineWidth = Math.max(3, w / 120);
      ctx.stroke();
    } else if (this.mode === 'orbit') {
      const cx = w / 2, cy = h / 2;
      const base = Math.min(w, h) * 0.2;
      const avg = d.reduce((s, v) => s + v, 0) / n;
      ctx.strokeStyle = this.gradient(0, h);
      ctx.lineWidth = 1.6;
      for (let ring = 0; ring < 3; ring++) {
        ctx.globalAlpha = 0.2 + ring * 0.1;
        ctx.beginPath();
        ctx.arc(cx, cy, base * (1 + ring * 0.38) + avg * 14, 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
      for (let i = 0; i < n; i += 2) {
        const a = (i / n) * Math.PI * 2 - Math.PI / 2 + this.t * 0.12;
        const r = base + d[i] * Math.min(w, h) * 0.3;
        const x = cx + Math.cos(a) * r;
        const y = cy + Math.sin(a) * r;
        const sz = 1.6 + d[i] * 5;
        ctx.fillStyle = i % 4 === 0 ? this.palette[1] : this.palette[0];
        ctx.globalAlpha = 0.35 + d[i] * 0.65;
        ctx.beginPath();
        ctx.arc(x, y, sz, 0, Math.PI * 2);
        ctx.fill();
      }
    } else if (this.mode === 'rings') {
      const cx = w / 2, cy = h / 2;
      const maxR = Math.min(w, h) * 0.46;
      ctx.lineWidth = Math.max(2, Math.min(w, h) / 90);
      for (let i = 0; i < 40; i++) {
        const v = d[Math.min(n - 1, Math.floor(i * n / 40))];
        const r = maxR * (i + 1) / 40;
        ctx.globalAlpha = 0.08 + v * 0.5;
        ctx.strokeStyle = i % 3 === 0 ? this.palette[1] : this.palette[0];
        ctx.beginPath();
        const off = Math.sin(i * 0.4 + this.t * 1.4) * 0.12;
        ctx.arc(cx, cy, r * (1 + off * 0.1), 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.globalAlpha = 0.9;
      const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, maxR * 0.5);
      g.addColorStop(0, this.palette[0]);
      g.addColorStop(1, 'transparent');
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(cx, cy, maxR * 0.5, 0, Math.PI * 2);
      ctx.fill();
    } else if (this.mode === 'ribbon') {
      const layers = 3;
      for (let l = 0; l < layers; l++) {
        ctx.beginPath();
        ctx.lineWidth = Math.max(1.2, w / 300);
        ctx.globalAlpha = 0.55 - l * 0.12;
        ctx.strokeStyle = this.palette[l % this.palette.length];
        for (let x = 0; x <= w; x += 3) {
          const p = x / w;
          const idx = Math.floor(p * n * 0.9);
          const v = d[idx] || 0;
          const y = h * (0.32 + l * 0.16) + Math.sin(p * 8 + this.t * (0.8 + l * 0.3)) * h * 0.05 + v * h * 0.22;
          if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }
    }
    ctx.restore();
  };

  NP.visualizer = { Visualizer, MODES };
})();
