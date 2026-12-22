/* Tishora My Wave: local taste model and rolling playback queue. */
(function () {
  'use strict';
  const NP = window.NP, P = NP.player, S = NP.store;
  const saved = S.get('myWave.taste', {}) || {};
  const taste = Object.assign(Object.create(null), saved);
  const recent = [];
  let generation = 0, searching = false, lastSearch = 0, seedIndex = 0;
  const discovered = new Set();
  const searched = new Map();
  const active = () => !!(P.state.context && P.state.context.type === 'my-wave');
  const norm = s => String(s || '').trim().toLowerCase();
  const playable = t => t && NP.providers.canPlay(t) &&
    (t.provider === 'local' || (NP.providers.state[t.provider] && NP.providers.state[t.provider].connected));
  const key = t => norm(t.artist) + '|' + norm(t.title);
  function signal(t, value) {
    if (!t) return;
    const a = taste[t.id] || { score: 0, plays: 0, skips: 0 };
    a.score = Math.max(-12, Math.min(12, (a.score || 0) * 0.9 + value));
    if (value > 0) a.plays++; else a.skips++;
    taste[t.id] = a;
    // Keep storage bounded.
    const ids = Object.keys(taste);
    if (ids.length > 1000) ids.slice(0, ids.length - 1000).forEach(id => delete taste[id]);
    S.set('myWave.taste', taste);
  }
  function candidates() {
    const seen = new Set(), out = [];
    NP.allTracks().forEach(t => {
      if (!playable(t) || seen.has(key(t))) return;
      seen.add(key(t)); out.push(t);
    });
    return out;
  }
  function pick(exclude) {
    const pool = candidates();
    if (!pool.length) return null;
    const st = P.state, liked = new Set(st.liked || []);
    const artists = new Map(), genres = new Map();
    const add = (m, k, v) => { if (k) m.set(k, (m.get(k) || 0) + v); };
    const byId = new Map(pool.map(t => [t.id, t]));
    (st.liked || []).forEach(id => {
      const t = byId.get(id); if (t) { add(artists, norm(t.artist), 3); add(genres, norm(t.genre), 2); }
    });
    (st.history || []).slice(0, 40).forEach((h, i) => {
      const t = byId.get(h.id); if (t) { const w = 1 / (1 + i / 10); add(artists, norm(t.artist), w); add(genres, norm(t.genre), w * .5); }
    });
    pool.forEach(t => {
      const a = taste[t.id]; if (a) { add(artists, norm(t.artist), a.score * .3); add(genres, norm(t.genre), a.score * .15); }
    });
    const current = P.current();
    let options = pool.filter(t => !current || key(t) !== key(current));
    if (!options.length) return null;
    const recentKeys = new Set(recent);
    const fresh = options.filter(t => !exclude.has(key(t)) && !recentKeys.has(key(t)));
    if (fresh.length) options = fresh;
    else {
      const notQueued = options.filter(t => !exclude.has(key(t)));
      if (notQueued.length) options = notQueued;
    }
    const hist = new Set((st.history || []).slice(0, 15).map(h => h.id));
    const weights = options.map(t => {
      let score = 1 + ((taste[t.id] || {}).score || 0) * .3;
      if (liked.has(t.id)) score -= 2;
      if (discovered.has(key(t))) score += 4;
      if (!liked.has(t.id) && !hist.has(t.id) && !recentKeys.has(key(t))) score += 2;
      score += Math.min(4, Math.max(-3, (artists.get(norm(t.artist)) || 0) * .25));
      score += Math.min(2, Math.max(-2, (genres.get(norm(t.genre)) || 0) * .2));
      if (hist.has(t.id) || recentKeys.has(key(t))) score -= 2;
      if (current && norm(current.artist) === norm(t.artist)) score -= 1.5;
      if (!hist.has(t.id) && !liked.has(t.id)) score += .8;
      return Math.max(.15, score);
    });
    let r = Math.random() * weights.reduce((a, b) => a + b, 0);
    for (let i = 0; i < options.length; i++) { r -= weights[i]; if (r <= 0) return options[i]; }
    return options[options.length - 1];
  }
  function fill() {
    if (!active()) return;
    const q = P.state.queue, exclude = new Set(q.slice(-25).map(key));
    let changed = false;
    while (q.length - P.state.index < 6) {
      const t = pick(exclude); if (!t) break;
      // Do not cycle a tiny catalog endlessly within the same batch.
      if (exclude.has(key(t))) break;
      q.push(t); exclude.add(key(t)); changed = true;
    }
    if (changed) { P.emit('queue'); P.persist(); }
  }
  async function discover() {
    if (searching || Date.now() - lastSearch < 15000 || !active()) return;
    const pool = candidates(), st = P.state;
    const liked = new Set(st.liked || []);
    const current = P.current();
    const seeds = [current, ...pool.filter(t => liked.has(t.id))].filter(t =>
      t && t.artist && ['yandex', 'vk', 'spotify'].includes(t.provider) &&
      NP.providers.state[t.provider] && NP.providers.state[t.provider].connected);
    const unique = [...new Map(seeds.map(t => [t.provider + '|' + norm(t.artist), t])).values()];
    if (!unique.length) return;
    let seed;
    for (let i = 0; i < unique.length; i++) {
      const t = unique[seedIndex++ % unique.length];
      if (Date.now() - (searched.get(t.provider + '|' + norm(t.artist)) || 0) > 300000) { seed = t; break; }
    }
    if (!seed) return;
    const provider = seed.provider;
    searching = true; lastSearch = Date.now();
    searched.set(provider + '|' + norm(seed.artist), lastSearch);
    const gen = generation;
    try {
      const result = await NP.providers.search(seed.artist, [provider]);
      if (gen !== generation || !active()) return;
      const existing = new Set(NP.allTracks().map(key));
      const ids = new Set(NP.allTracks().map(t => t.id));
      (result[provider] || []).forEach(t => {
        if (playable(t) && !ids.has(t.id) && !existing.has(key(t))) {
          NP.liveTracks.push(t); ids.add(t.id); existing.add(key(t)); discovered.add(key(t));
        }
      });
      fill();
    } catch (e) { console.warn('[my-wave discovery]', e); }
    finally { searching = false; }
  }
  function remember(t) {
    if (!t) return;
    recent.unshift(key(t)); if (recent.length > 30) recent.pop();
  }
  function feedback(ended) {
    const t = P.current(); if (!t) return;
    const duration = NP.audio.getDuration(), time = NP.audio.getTime();
    if (ended || (duration > 0 && time / duration >= .75)) signal(t, 2);
    else if (duration > 0 && time / duration < .35) signal(t, -2);
    remember(t);
  }
  const oldContext = P.playContext;
  P.playContext = function (tracks, index, context) {
    generation++;
    if (context && context.type !== 'my-wave') this.state.context = null;
    return oldContext.call(this, tracks, index, context);
  };
  const oldNext = P.next;
  P.next = async function (manual = true) {
    if (active()) { feedback(false); fill(); }
    return oldNext.call(this, manual);
  };
  const oldEnded = P.onEnded;
  P.onEnded = function () {
    if (active() && !(this.state.sleep && this.state.sleep.mode === 'end')) {
      feedback(true); fill();
    }
    return oldEnded.call(this);
  };
  const oldIndex = P.nextIndex;
  P.nextIndex = function (manual) {
    if (active() && this.state.repeat !== 'one' && this.state.index >= this.state.queue.length - 1) {
      fill();
      if (this.state.index >= this.state.queue.length - 1) return -1;
    }
    return oldIndex.call(this, manual);
  };
  const oldFade = P.maybeCrossfade;
  P.maybeCrossfade = function (d) { if (!active()) return oldFade.call(this, d); };
  const oldLike = P.toggleLike;
  P.toggleLike = function (id) {
    const t = NP.getTrack(id || (this.current() && this.current().id));
    const wasLiked = t && this.isLiked(t.id);
    const result = oldLike.call(this, id);
    if (active() && t) signal(t, wasLiked ? -2 : 4);
    return result;
  };
  NP.myWave = {
    start() {
      if (P.gated()) return;
      const t = pick(new Set());
      if (!t) { NP.toast('Недостаточно доступных треков', { type: 'info', sub: 'Добавьте музыку в библиотеку' }); return; }
      if (P.state.shuffle) P.toggleShuffle();
      P.state.repeat = 'off'; P.emit('repeat');
      recent.length = 0;
      P.playContext([t], 0, { type: 'my-wave', id: 'my-wave', name: 'Моя волна' });
      fill(); discover();
    },
    active,
    stop() {
      if (!active()) return;
      generation++;
      P.state.context = null;
      P.state.queue = P.state.queue.slice(0, P.state.index + 1);
      P.emit('queue'); P.persist();
    }
  };
  NP.bus.on('player:track', t => { if (t && active()) { fill(); discover(); } });
})();
