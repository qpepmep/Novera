/* Tishora animated backgrounds: one canvas, eight visual identities */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  const PALETTES = {
    aurora: ['#9ad1c3', '#8fb8de', '#b7a8e0'],
    nebula: ['#b3a1e6', '#d2a0c4', '#8ea8dc'],
    neon: ['#e88bb5', '#86c7d6', '#d4bf7c'],
    vinyl: ['#d6a26a', '#d18a80', '#dcc089'],
    sakura: ['#dda0b3', '#e0c3ca', '#b5a1d4'],
    cyber: ['#86cfb4', '#89bfd4', '#d0cc8a'],
    sunset: ['#dc977a', '#cc8191', '#d9b67f'],
    minimal: ['#4d5cc7', '#2f8fbf', '#b05f95'],
  };

  function rand(a, b) { return a + Math.random() * (b - a); }

  function Background(canvas) {
    this.canvas = canvas;
    this.ctx = canvas ? canvas.getContext('2d') : null;
    this.theme = 'aurora';
    this.enabled = true;
    this.reduce = false;
    this.running = false;
    this.t = 0;
    this.last = 0;
    this.dpr = 1;
    this.w = 1;
    this.h = 1;
    this.stars = [];
    this.petals = [];
    this.dust = [];
    this.rain = [];
    this.blobs = [];
    this.raf = 0;
    this.resize();
    const self = this;
    window.addEventListener('resize', () => self.resize());
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) self.stop();
      else if (self.enabled) self.start();
    });
  }

  Background.prototype.resize = function () {
    if (!this.canvas) return;
    const r = this.canvas.getBoundingClientRect();
    this.dpr = Math.min(2, window.devicePixelRatio || 1);
    this.w = Math.max(1, Math.floor(r.width));
    this.h = Math.max(1, Math.floor(r.height));
    this.canvas.width = Math.floor(this.w * this.dpr);
    this.canvas.height = Math.floor(this.h * this.dpr);
    this.ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    this.seed();
  };

  Background.prototype.seed = function () {
    const w = this.w, h = this.h;
    this.stars = Array.from({ length: 130 }, () => ({
      x: Math.random() * w, y: Math.random() * h,
      r: rand(0.4, 1.7), a: rand(0.2, 0.9), s: rand(0.4, 1.6), p: Math.random() * 6.28,
    }));
    this.petals = Array.from({ length: 26 }, () => ({
      x: Math.random() * w, y: Math.random() * h, r: rand(3, 8),
      vy: rand(8, 26), vx: rand(-14, 8), rot: Math.random() * 6.28, vr: rand(-0.8, 0.8),
      a: rand(0.25, 0.7), hue: Math.random(),
    }));
    this.dust = Array.from({ length: 70 }, () => ({
      x: Math.random() * w, y: Math.random() * h, r: rand(0.5, 2.2),
      vx: rand(-4, 4), vy: rand(-3, 3), a: rand(0.1, 0.5),
    }));
    this.rain = Array.from({ length: Math.ceil(w / 16) }, () => ({
      x: Math.random() * w, y: Math.random() * h, len: rand(8, 26), sp: rand(90, 260), a: rand(0.05, 0.26),
    }));
    this.blobs = Array.from({ length: 5 }, (_, i) => ({
      x: Math.random(), y: Math.random(), r: rand(0.22, 0.5),
      dx: rand(-0.012, 0.012), dy: rand(-0.01, 0.01), p: Math.random() * 6.28, i,
    }));
  };

  Background.prototype.setTheme = function (id) {
    this.theme = id || 'aurora';
    this.seed();
    if (this.enabled) this.start(); else this.clearStatic();
  };

  Background.prototype.setEnabled = function (on) {
    this.enabled = !!on;
    if (!on) { this.stop(); this.clearStatic(); }
    else this.start();
  };

  Background.prototype.setReduce = function (on) {
    this.reduce = !!on;
    if (this.enabled) this.start();
  };

  Background.prototype.clearStatic = function () {
    if (!this.ctx) return;
    this.ctx.clearRect(0, 0, this.w, this.h);
  };

  Background.prototype.start = function () {
    if (this.running || !this.ctx) return;
    if (this.reduce) { this.drawOnce(); return; }
    this.running = true;
    const self = this;
    let last = performance.now();
    const loop = (now) => {
      if (!self.running) return;
      const dt = Math.min(60, now - last);
      last = now;
      self.t += dt / 1000;
      self.draw(dt / 1000);
      self.raf = requestAnimationFrame(loop);
    };
    this.raf = requestAnimationFrame(loop);
  };

  Background.prototype.stop = function () {
    this.running = false;
    cancelAnimationFrame(this.raf);
  };

  Background.prototype.drawOnce = function () {
    this.stop();
    this.draw(0.016);
  };

  Background.prototype.pal = function () { return PALETTES[this.theme] || PALETTES.aurora; };

  Background.prototype.draw = function (dt) {
    const ctx = this.ctx;
    if (!ctx) return;
    const w = this.w, h = this.h, t = this.t, pal = this.pal();
    ctx.clearRect(0, 0, w, h);
    ctx.save();

    if (this.theme === 'aurora') {
      ctx.globalCompositeOperation = 'lighter';
      this.blobs.forEach((b, i) => {
        const x = (b.x + Math.sin(t * 0.12 + b.p) * 0.12) * w;
        const y = (b.y + Math.cos(t * 0.09 + b.p * 1.4) * 0.1) * h;
        const r = b.r * Math.min(w, h) * (1 + Math.sin(t * 0.2 + i) * 0.08);
        const g = ctx.createRadialGradient(x, y, 0, x, y, r);
        g.addColorStop(0, hexA(pal[i % 3], 0.22));
        g.addColorStop(1, hexA(pal[i % 3], 0));
        ctx.fillStyle = g;
        ctx.beginPath(); ctx.arc(x, y, r, 0, 6.2832); ctx.fill();
      });
      ctx.globalCompositeOperation = 'source-over';
      this.stars.forEach((s) => {
        s.p += dt * 0.8;
        ctx.globalAlpha = s.a * (0.55 + 0.45 * Math.sin(s.p));
        ctx.fillStyle = '#eaffff';
        ctx.beginPath(); ctx.arc(s.x, s.y, s.r, 0, 6.2832); ctx.fill();
      });
    } else if (this.theme === 'nebula') {
      ctx.globalCompositeOperation = 'lighter';
      this.blobs.forEach((b, i) => {
        const x = (b.x + Math.sin(t * 0.05 + b.p) * 0.08) * w;
        const y = (b.y + Math.cos(t * 0.04 + b.p) * 0.06) * h;
        const r = b.r * Math.min(w, h) * 1.15;
        const g = ctx.createRadialGradient(x, y, 0, x, y, r);
        g.addColorStop(0, hexA(pal[i % 3], 0.17));
        g.addColorStop(0.6, hexA(pal[(i + 1) % 3], 0.06));
        g.addColorStop(1, 'transparent');
        ctx.fillStyle = g;
        ctx.beginPath(); ctx.arc(x, y, r, 0, 6.2832); ctx.fill();
      });
      ctx.globalCompositeOperation = 'source-over';
      this.stars.forEach((s) => {
        s.p += dt * 0.5 * s.s;
        ctx.globalAlpha = s.a * (0.4 + 0.6 * Math.abs(Math.sin(s.p)));
        ctx.fillStyle = '#fff';
        ctx.beginPath(); ctx.arc(s.x, s.y, s.r, 0, 6.2832); ctx.fill();
        if (s.r > 1.3) {
          ctx.globalAlpha *= 0.4;
          ctx.fillRect(s.x - 3, s.y - 0.3, 6, 0.6);
          ctx.fillRect(s.x - 0.3, s.y - 3, 0.6, 6);
        }
      });
    } else if (this.theme === 'neon') {
      const horizon = h * 0.58;
      const sky = ctx.createLinearGradient(0, 0, 0, horizon);
      sky.addColorStop(0, '#12021f');
      sky.addColorStop(0.55, '#3a0b46');
      sky.addColorStop(1, '#ff2e97');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, horizon);
      const sunR = Math.min(w, h) * 0.16;
      const sunY = horizon - sunR * 0.25;
      const sg = ctx.createLinearGradient(0, sunY - sunR, 0, sunY + sunR);
      sg.addColorStop(0, '#ffd319');
      sg.addColorStop(0.5, '#ff7a45');
      sg.addColorStop(1, '#ff2e97');
      ctx.globalAlpha = 0.92;
      ctx.fillStyle = sg;
      ctx.beginPath(); ctx.arc(w * 0.5, sunY, sunR, Math.PI, 0); ctx.fill();
      ctx.globalAlpha = 1;
      ctx.fillStyle = '#12021f';
      for (let i = 0; i < 7; i++) {
        const yy = sunY - sunR * 0.05 + i * (sunR * 0.16);
        ctx.fillRect(w * 0.5 - sunR, yy, sunR * 2, sunR * 0.05 + i * 0.6);
      }
      ctx.strokeStyle = hexA('#00e5ff', 0.5);
      ctx.lineWidth = 1;
      for (let i = 0; i < 22; i++) {
        const p = ((i / 22) + (t * 0.05) % (1 / 22)) % 1;
        const y = horizon + Math.pow(p, 2.2) * (h - horizon);
        ctx.globalAlpha = 0.08 + p * 0.35;
        ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
      }
      const vpx = w / 2;
      for (let i = -14; i <= 14; i++) {
        ctx.globalAlpha = 0.28;
        ctx.beginPath();
        ctx.moveTo(vpx + i * (w / 10), h);
        ctx.lineTo(vpx + i * 6, horizon);
        ctx.stroke();
      }
      const floor = ctx.createLinearGradient(0, horizon, 0, h);
      floor.addColorStop(0, 'rgba(18,2,31,0)');
      floor.addColorStop(1, 'rgba(18,2,31,0.92)');
      ctx.globalAlpha = 1;
      ctx.fillStyle = floor;
      ctx.fillRect(0, horizon, w, h - horizon);
      this.stars.forEach((s) => {
        if (s.y > horizon) return;
        ctx.globalAlpha = s.a * 0.7;
        ctx.fillStyle = '#fff';
        ctx.fillRect(s.x, s.y, s.r, s.r);
      });
    } else if (this.theme === 'vinyl') {
      const cx = w * 0.5, cy = h * 0.5;
      const R = Math.min(w, h) * 0.42;
      ctx.globalAlpha = 0.55;
      const warm = ctx.createRadialGradient(cx, cy, 0, cx, cy, R * 1.6);
      warm.addColorStop(0, hexA('#f59e0b', 0.22));
      warm.addColorStop(1, 'transparent');
      ctx.fillStyle = warm;
      ctx.fillRect(0, 0, w, h);
      ctx.globalAlpha = 1;
      ctx.save();
      ctx.translate(cx, cy);
      ctx.rotate(t * 0.09);
      const disc = ctx.createRadialGradient(0, 0, R * 0.1, 0, 0, R);
      disc.addColorStop(0, '#1a1210');
      disc.addColorStop(0.6, '#0e0a09');
      disc.addColorStop(1, '#221713');
      ctx.fillStyle = disc;
      ctx.beginPath(); ctx.arc(0, 0, R, 0, 6.2832); ctx.fill();
      for (let i = 1; i < 26; i++) {
        ctx.strokeStyle = 'rgba(255,220,180,' + (0.02 + (i % 4) * 0.008) + ')';
        ctx.lineWidth = 1;
        ctx.beginPath(); ctx.arc(0, 0, R * (0.12 + i * 0.034), 0, 6.2832); ctx.stroke();
      }
      ctx.strokeStyle = hexA('#fcd34d', 0.22);
      ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.arc(0, 0, R * 0.98, 0.4, 2.4); ctx.stroke();
      ctx.fillStyle = hexA('#fb7185', 0.85);
      ctx.beginPath(); ctx.arc(0, 0, R * 0.11, 0, 6.2832); ctx.fill();
      ctx.fillStyle = '#160f0d';
      ctx.beginPath(); ctx.arc(0, 0, R * 0.012, 0, 6.2832); ctx.fill();
      ctx.restore();
      this.dust.forEach((p) => {
        p.x += p.vx * dt; p.y += p.vy * dt;
        if (p.x < -5) p.x = w + 5; if (p.x > w + 5) p.x = -5;
        if (p.y < -5) p.y = h + 5; if (p.y > h + 5) p.y = -5;
        ctx.globalAlpha = p.a * 0.7;
        ctx.fillStyle = '#ffe9c9';
        ctx.beginPath(); ctx.arc(p.x, p.y, p.r, 0, 6.2832); ctx.fill();
      });
    } else if (this.theme === 'sakura') {
      const water = h * 0.72;
      const sky = ctx.createLinearGradient(0, 0, 0, water);
      sky.addColorStop(0, '#1b0f2b');
      sky.addColorStop(1, '#3b1733');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, water);
      ctx.fillStyle = 'rgba(255,209,220,0.06)';
      ctx.beginPath(); ctx.arc(w * 0.72, h * 0.24, Math.min(w, h) * 0.16, 0, 6.2832); ctx.fill();
      const wat = ctx.createLinearGradient(0, water, 0, h);
      wat.addColorStop(0, 'rgba(59,23,51,0.9)');
      wat.addColorStop(1, 'rgba(12,7,20,1)');
      ctx.fillStyle = wat;
      ctx.fillRect(0, water, w, h - water);
      for (let i = 0; i < 16; i++) {
        const y = water + i * (h - water) / 16;
        ctx.globalAlpha = 0.05 + 0.05 * Math.sin(t + i);
        ctx.fillStyle = '#ffd1dc';
        ctx.fillRect(0, y, w, 1);
      }
      this.petals.forEach((p) => {
        p.y += p.vy * dt; p.x += (p.vx + Math.sin(t + p.rot) * 10) * dt; p.rot += p.vr * dt;
        if (p.y > h + 20) { p.y = -20; p.x = Math.random() * w; }
        if (p.x < -20) p.x = w + 20; if (p.x > w + 20) p.x = -20;
        ctx.save();
        ctx.translate(p.x, p.y);
        ctx.rotate(p.rot);
        ctx.globalAlpha = p.a;
        ctx.fillStyle = p.hue > 0.5 ? '#ffd1dc' : '#ff8fb3';
        ctx.beginPath();
        ctx.ellipse(0, 0, p.r, p.r * 0.55, 0, 0, 6.2832);
        ctx.fill();
        ctx.restore();
      });
    } else if (this.theme === 'cyber') {
      ctx.fillStyle = '#020a07';
      ctx.fillRect(0, 0, w, h);
      const glow = ctx.createRadialGradient(w * 0.5, h * 0.2, 0, w * 0.5, h * 0.2, Math.max(w, h) * 0.8);
      glow.addColorStop(0, 'rgba(0,255,157,0.10)');
      glow.addColorStop(1, 'transparent');
      ctx.fillStyle = glow;
      ctx.fillRect(0, 0, w, h);
      ctx.font = Math.max(10, Math.floor(w / 120)) + 'px Consolas, monospace';
      ctx.textAlign = 'center';
      this.rain.forEach((r, i) => {
        r.y += r.sp * dt;
        if (r.y > h + 40) { r.y = -40; r.x = Math.random() * w; }
        const chars = '01アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモ';
        for (let k = 0; k < 6; k++) {
          const ch = chars[(Math.floor(r.x + k * 7 + t * 3) + i * 5) % chars.length];
          ctx.globalAlpha = Math.max(0, r.a - k * 0.035);
          ctx.fillStyle = k === 0 ? '#d6ffe9' : '#00ff9d';
          ctx.fillText(ch, r.x, r.y - k * r.len * 0.55);
        }
      });
      ctx.globalAlpha = 0.06;
      ctx.fillStyle = '#000';
      for (let y = 0; y < h; y += 3) ctx.fillRect(0, y, w, 1);
    } else if (this.theme === 'sunset') {
      const sky = ctx.createLinearGradient(0, 0, 0, h);
      sky.addColorStop(0, '#2a0a2e');
      sky.addColorStop(0.42, '#7a1f45');
      sky.addColorStop(0.68, '#ff7a45');
      sky.addColorStop(1, '#ffc24b');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, h);
      const sunR = Math.min(w, h) * 0.2;
      const sg = ctx.createRadialGradient(w * 0.5, h * 0.62, 0, w * 0.5, h * 0.62, sunR * 2.2);
      sg.addColorStop(0, 'rgba(255,246,200,0.95)');
      sg.addColorStop(0.35, 'rgba(255,194,75,0.5)');
      sg.addColorStop(1, 'transparent');
      ctx.fillStyle = sg;
      ctx.fillRect(0, 0, w, h);
      ctx.fillStyle = '#fff4d6';
      ctx.globalAlpha = 0.9;
      ctx.beginPath(); ctx.arc(w * 0.5, h * 0.62, sunR, 0, 6.2832); ctx.fill();
      ctx.globalAlpha = 1;
      for (let l = 0; l < 4; l++) {
        ctx.beginPath();
        ctx.lineWidth = 2 + l;
        ctx.strokeStyle = hexA(['#ff3d81', '#ff7a45', '#ffc24b', '#ffd1a1'][l], 0.5 - l * 0.08);
        for (let x = 0; x <= w; x += 6) {
          const p = x / w;
          const y = h * (0.78 + l * 0.055) + Math.sin(p * 5 + t * (0.5 + l * 0.16) + l) * h * 0.022;
          if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }
    } else if (this.theme === 'minimal') {
      const bg = ctx.createLinearGradient(0, 0, w, h);
      bg.addColorStop(0, '#f7f8fc');
      bg.addColorStop(0.5, '#eef1f8');
      bg.addColorStop(1, '#f5f2fb');
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, w, h);
      this.blobs.forEach((b, i) => {
        const x = (b.x + Math.sin(t * 0.06 + b.p) * 0.06) * w;
        const y = (b.y + Math.cos(t * 0.05 + b.p) * 0.05) * h;
        const r = b.r * Math.min(w, h) * 0.9;
        const g = ctx.createRadialGradient(x, y, 0, x, y, r);
        g.addColorStop(0, hexA(pal[i % 3], 0.13));
        g.addColorStop(1, hexA(pal[i % 3], 0));
        ctx.fillStyle = g;
        ctx.beginPath(); ctx.arc(x, y, r, 0, 6.2832); ctx.fill();
      });
      ctx.strokeStyle = hexA(pal[0], 0.1);
      ctx.lineWidth = 1;
      for (let i = 0; i < 3; i++) {
        ctx.beginPath();
        ctx.arc(w * (0.18 + i * 0.32), h * (0.7 - i * 0.12), Math.min(w, h) * (0.1 + i * 0.05), 0, 6.2832);
        ctx.stroke();
      }
    }
    ctx.restore();
  };

  function hexA(hex, a) {
    const m = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex || '');
    if (!m) return 'rgba(255,255,255,' + a + ')';
    return 'rgba(' + parseInt(m[1], 16) + ',' + parseInt(m[2], 16) + ',' + parseInt(m[3], 16) + ',' + a + ')';
  }

  NP.background = { Background, PALETTES };
})();
