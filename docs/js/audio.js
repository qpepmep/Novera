/* Tishora audio engine: dual decks, Web Audio EQ, analyser, crossfade */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});
  const bus = NP.bus;

  const EQ_FREQS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  const EQ_PRESETS = {
    flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    bass: [8, 7, 5, 2, 0, -1, -1, 0, 1, 2],
    electronic: [7, 5, 2, 0, -1, 1, 2, 4, 5, 5],
    vocal: [-2, -1, 0, 2, 4, 5, 4, 2, 0, -1],
    rock: [5, 4, 2, 0, -1, 0, 2, 4, 5, 4],
    lofi: [5, 4, 2, 0, -2, -3, -2, -1, 0, -2],
    jazz: [3, 2, 1, 2, 1, 0, 1, 2, 3, 3],
    classical: [4, 3, 2, 1, 0, 0, 1, 2, 3, 4],
    night: [2, 3, 2, 1, 0, 0, -1, -2, -3, -4],
  };

  function Deck(engine, idx) {
    this.engine = engine;
    this.idx = idx;
    this.mode = null;
    this.track = null;
    this.fade = 1;
    this.ready = false;
    this.bindElement(new Audio());
  }

  Deck.prototype.bindElement = function (el) {
    const self = this;
    el.preload = 'auto';
    el.setAttribute('playsinline', '');
    this.el = el;
    this.el.addEventListener('ended', function () {
      if (self.engine.crossfading) return;
      if (self.engine.activeDeck() === self) self.engine.emit('ended', { track: self.track });
    });
    this.el.addEventListener('error', function () {
      const err = self.el.error;
      if (self._errNotified) return;
      self._errNotified = true;
      self.engine.emit('error', { track: self.track, code: err && err.code, message: 'Не удалось загрузить аудио' });
      if (self._failLoad) self._failLoad();
    });
    this.el.addEventListener('loadedmetadata', function () {
      self.ready = true;
      self.engine.emit('metadata', { track: self.track, duration: self.el.duration || (self.track && self.track.duration) || 0, deck: self.idx });
    });
    this.el.addEventListener('play', function () {
      if (self.engine.activeDeck() === self) self.engine.emit('playing', { track: self.track });
    });
    this.el.addEventListener('pause', function () {
      if (self.engine.activeDeck() === self) self.engine.emit('paused', { track: self.track });
    });
  };

  Deck.prototype.setMode = function (mode) {
    if (this.mode === mode) return;
    this._cancelPendingLoad();
    if (this.el) this.el.pause();
    if (this.gain) { try { this.gain.disconnect(); } catch (e) {} }
    this.source = null;
    this.filters = null;
    this.gain = null;
    this.mode = mode;
    const fresh = new Audio();
    this.bindElement(fresh);
  };

  Deck.prototype._cancelPendingLoad = function () {
    if (this._pendingCleanup) { try { this._pendingCleanup(); } catch (e) {} this._pendingCleanup = null; }
    this._failLoad = null;
  };

  /* Единая точка сообщения об ошибке запуска: без дублей тостов и без шума при
     прерывании (AbortError), когда пользователь просто выбрал другой трек. */
  Deck.prototype._reportPlayError = function (e) {
    if (!e) return;
    const name = e.name || '';
    if (name === 'AbortError') return;
    if (name === 'NotAllowedError') {
      this.engine.emit('error', { track: this.track, message: e.message, blocked: true });
      return;
    }
    if (this._errNotified) { if (this._failLoad) this._failLoad(); return; }
    if (this.el && this.el.error) return; // ошибку уже показал обработчик error
    this._errNotified = true;
    this.engine.emit('error', { track: this.track, message: 'Не удалось загрузить аудио' });
    if (this._failLoad) this._failLoad();
  };

  Deck.prototype.ensureWebAudio = function () {
    const eng = this.engine;
    eng.ensureCtx();
    if (this.source) return;
    this.source = eng.ctx.createMediaElementSource(this.el);
    this.filters = EQ_FREQS.map((f) => {
      const b = eng.ctx.createBiquadFilter();
      b.type = 'peaking';
      b.frequency.value = f;
      b.Q.value = 1.05;
      b.gain.value = 0;
      return b;
    });
    this.gain = eng.ctx.createGain();
    this.gain.gain.value = this.fade;
    let node = this.source;
    this.filters.forEach((f) => { node.connect(f); node = f; });
    node.connect(this.gain);
    this.gain.connect(eng.master);
    this.applyEQ();
    this.applyVolume();
  };

  Deck.prototype.applyEQ = function () {
    if (!this.filters) return;
    const eq = this.engine.eq;
    const on = this.engine.eqEnabled;
    this.filters.forEach((f, i) => { f.gain.value = on ? (eq[i] || 0) : 0; });
  };

  Deck.prototype.applyVolume = function () {
    if (this.mode === 'webaudio' && this.gain) {
      this.gain.gain.value = this.fade;
      this.el.volume = 1;
    } else {
      this.el.volume = Math.max(0, Math.min(1, this.engine.volume * this.fade * (this.engine.muted ? 0 : 1)));
    }
  };

  Deck.prototype.play = async function () {
    const eng = this.engine;
    this.applyVolume();
    if (this.mode === 'webaudio') {
      eng.ensureCtx();
      this.ensureWebAudio();
    }
    /* Запускаем элемент сразу, не дожидаясь resume() аудиоконтекста: для удалённых
       потоков (plain) Web Audio вообще не нужен, а для webaudio звук догонит после resume. */
    let started;
    try { started = this.el.play(); } catch (e) { this._reportPlayError(e); return; }
    if (this.mode === 'webaudio' && eng.ctx && eng.ctx.state === 'suspended') {
      try { await eng.ctx.resume(); } catch (e) {}
    }
    try { await started; } catch (e) { this._reportPlayError(e); }
  };

  Deck.prototype.pause = function () { try { this.el.pause(); } catch (e) {} };

  Deck.prototype.load = function (track, autoplay) {
    const eng = this.engine;
    this.track = track;
    const mode = eng.modeFor(track);
    if (!mode) return Promise.reject(new Error('Нет источника для воспроизведения'));
    this._cancelPendingLoad();
    this.setMode(mode);
    if (mode === 'webaudio') this.ensureWebAudio();
    this.ready = false;
    this._errNotified = false;
    this.el.src = track.src;
    this.el.playbackRate = eng.speed;
    this.applyVolume();
    const wait = new Promise((resolve, reject) => {
      let done = false;
      const cleanup = () => {
        this.el.removeEventListener('loadedmetadata', onMeta);
        this.el.removeEventListener('error', onErr);
        clearTimeout(timer);
        if (this._pendingCleanup === cleanup) { this._pendingCleanup = null; this._failLoad = null; }
      };
      const onMeta = () => { if (done) return; done = true; cleanup(); resolve(); };
      const fail = () => { if (done) return; done = true; cleanup(); reject(new Error('Не удалось загрузить аудио')); };
      const onErr = () => fail();
      const timer = setTimeout(() => { if (done) return; done = true; cleanup(); resolve(); }, 12000);
      this._pendingCleanup = cleanup;
      this._failLoad = fail;
      this.el.addEventListener('loadedmetadata', onMeta);
      this.el.addEventListener('error', onErr);
    });
    this.el.load();
    /* Важно: play() вызывается сразу после load(), а не после ожидания метаданных —
       звук начинается с первым доступным байтом, без лишнего круга задержки. */
    if (autoplay) this.play();
    return wait;
  };

  function Engine() {
    this.ctx = null;
    this.master = null;
    this.analyser = null;
    this.decks = [new Deck(this, 0), new Deck(this, 1)];
    this.active = 0;
    this.volume = 0.82;
    this.muted = false;
    this.speed = 1;
    this.eq = EQ_PRESETS.flat.slice();
    this.eqEnabled = true;
    this.crossfading = false;
    this.timer = null;
    this.spectrum = null;
  }

  Engine.prototype.on = function (evt, fn) { return bus.on('audio:' + evt, fn); };
  Engine.prototype.emit = function (evt, data) { bus.emit('audio:' + evt, data); };
  Engine.prototype.activeDeck = function () { return this.decks[this.active]; };
  Engine.prototype.otherDeck = function () { return this.decks[1 - this.active]; };

  Engine.prototype.ensureCtx = function () {
    if (this.ctx) return;
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    this.ctx = new AC();
    this.master = this.ctx.createGain();
    this.master.gain.value = this.muted ? 0 : this.volume;
    this.analyser = this.ctx.createAnalyser();
    this.analyser.fftSize = 2048;
    this.analyser.smoothingTimeConstant = 0.82;
    this.master.connect(this.analyser);
    this.analyser.connect(this.ctx.destination);
  };

  Engine.prototype.modeFor = function (track) {
    if (!track || !track.src) return null;
    try {
      const u = new URL(track.src, location.href);
      if (u.protocol === 'blob:' || u.protocol === 'data:' || u.origin === location.origin) return 'webaudio';
      return 'plain';
    } catch (e) { return 'plain'; }
  };

  Engine.prototype.load = async function (track, autoplay = true) {
    const deck = this.activeDeck();
    await deck.load(track, autoplay);
    this.emit('loaded', { track, duration: this.getDuration() });
    this.startTimer();
    return true;
  };

  Engine.prototype.play = function () {
    const deck = this.activeDeck();
    if (!deck.track) return;
    deck.play();
    this.startTimer();
  };

  Engine.prototype.pause = function () {
    this.activeDeck().pause();
  };

  Engine.prototype.toggle = function () {
    const d = this.activeDeck();
    if (!d.track) return;
    if (d.el.paused) this.play(); else this.pause();
  };

  Engine.prototype.seek = function (t) {
    const d = this.activeDeck();
    if (!d.track) return;
    const dur = this.getDuration();
    d.el.currentTime = Math.max(0, Math.min(dur || 0, t));
    this.emit('seek', { time: d.el.currentTime });
    this.emitTime();
  };

  Engine.prototype.getTime = function () {
    const d = this.activeDeck();
    return d && d.el ? (d.el.currentTime || 0) : 0;
  };

  Engine.prototype.getDuration = function () {
    const d = this.activeDeck();
    if (!d) return 0;
    if (d.el && isFinite(d.el.duration) && d.el.duration > 0) return d.el.duration;
    return (d.track && d.track.duration) || 0;
  };

  Engine.prototype.getBuffered = function () {
    const d = this.activeDeck();
    if (!d || !d.el || !d.el.buffered || !d.el.buffered.length) return 0;
    try { return d.el.buffered.end(d.el.buffered.length - 1) / (this.getDuration() || 1); } catch (e) { return 0; }
  };

  Engine.prototype.setVolume = function (v) {
    this.volume = NP.utils.clamp(v, 0, 1);
    if (this.master) this.master.gain.value = this.muted ? 0 : this.volume;
    this.decks.forEach((d) => d.applyVolume());
    this.emit('volume', { volume: this.volume, muted: this.muted });
  };

  Engine.prototype.setMuted = function (m) {
    this.muted = !!m;
    if (this.master) this.master.gain.value = this.muted ? 0 : this.volume;
    this.decks.forEach((d) => d.applyVolume());
    this.emit('volume', { volume: this.volume, muted: this.muted });
  };

  Engine.prototype.setSpeed = function (s) {
    this.speed = s;
    this.decks.forEach((d) => { if (d.el) d.el.playbackRate = s; });
    this.emit('speed', { speed: s });
  };

  Engine.prototype.setEQ = function (bands) {
    this.eq = bands.slice(0, EQ_FREQS.length);
    this.decks.forEach((d) => d.applyEQ());
  };

  Engine.prototype.setEQEnabled = function (on) {
    this.eqEnabled = !!on;
    this.decks.forEach((d) => d.applyEQ());
  };

  Engine.prototype.emitTime = function () {
    const d = this.activeDeck();
    if (!d || !d.track) return;
    this.emit('time', {
      time: this.getTime(), duration: this.getDuration(), buffered: this.getBuffered(),
      playing: d.el && !d.el.paused, track: d.track,
    });
  };

  Engine.prototype.startTimer = function () {
    if (this.timer) return;
    const self = this;
    this.timer = setInterval(function () {
      const d = self.activeDeck();
      if (d && d.el && !d.el.paused) self.emitTime();
    }, 120);
  };

  Engine.prototype.spectrumData = function (arr) {
    if (!this.analyser) return false;
    const d = this.activeDeck();
    if (!d || d.mode !== 'webaudio' || d.el.paused) return false;
    this.analyser.getByteFrequencyData(arr);
    return true;
  };

  Engine.prototype.waveData = function (arr) {
    if (!this.analyser) return false;
    const d = this.activeDeck();
    if (!d || d.mode !== 'webaudio') return false;
    this.analyser.getByteTimeDomainData(arr);
    return true;
  };

  Engine.prototype.crossfadeTo = async function (track, seconds) {
    if (!track || !track.src || seconds <= 0.2) {
      this.crossfading = false;
      await this.load(track, true);
      return false;
    }
    const from = this.activeDeck();
    const to = this.otherDeck();
    this.crossfading = true;
    try {
      await to.load(track, false);
      to.fade = 0;
      to.applyVolume();
      await to.play();
      const start = performance.now();
      const dur = seconds * 1000;
      await new Promise((resolve) => {
        const tick = () => {
          const p = Math.min(1, (performance.now() - start) / dur);
          const eased = p * p * (3 - 2 * p);
          from.fade = 1 - eased;
          to.fade = eased;
          from.applyVolume();
          to.applyVolume();
          if (p >= 1) { resolve(); return; }
          requestAnimationFrame(tick);
        };
        tick();
      });
      from.pause();
      from.fade = 1;
      from.el.removeAttribute('src');
      try { from.el.load(); } catch (e) {}
      this.active = 1 - this.active;
      this.crossfading = false;
      this.emit('crossfaded', { track, duration: this.getDuration() });
      this.emitTime();
      return true;
    } catch (e) {
      this.crossfading = false;
      to.pause();
      this.emit('error', { message: e.message, track });
      return false;
    }
  };

  Engine.prototype.stop = function () {
    this.decks.forEach((d) => { d.pause(); try { d.el.removeAttribute('src'); d.el.load(); } catch (e) {} d.track = null; });
    this.emitTime();
  };

  const engine = new Engine();
  engine.EQ_FREQS = EQ_FREQS;
  engine.EQ_PRESETS = EQ_PRESETS;
  NP.audio = engine;
})();
