/* Novera demo catalog */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});
  const meta = (window.NP && NP.AUDIO_META) || {};

  const T = (t) => Object.assign({
    provider: 'demo', src: 'assets/audio/' + t.id + '.mp3',
    duration: (meta[t.id] && meta[t.id].duration) || t.duration || 110,
  }, t, { cover: 'assets/covers/' + t.cover + '.svg' });

  NP.TRACKS = [
    T({
      id: 'aurora-drift', cover: 'aurora', title: 'Aurora Drift', artist: 'Lumen Tide', album: 'Polar Light',
      year: 2025, genre: 'Ambient', bpm: 92, key: 'A minor', mood: 'Спокойствие', plays: 2847000, duration: 117,
      colors: ['#2dd4bf', '#8b5cf6'],
      description: 'Медленные волны синтезаторов и стеклянные колокольчики — саундтрек к полярной ночи.',
    }),
    T({
      id: 'neon-highway', cover: 'neon', title: 'Neon Highway', artist: 'Kassette Dreams', album: 'Midnight Arcade',
      year: 2024, genre: 'Synthwave', bpm: 104, key: 'F# dorian', mood: 'Драйв', plays: 5210000, duration: 104,
      colors: ['#ff2e97', '#00e5ff'],
      description: 'Ретровейв-полотно: арпеджиаторы, аналоговый бас и огни ночного шоссе.',
    }),
    T({
      id: 'midnight-rain', cover: 'rain', title: 'Midnight Rain', artist: 'Velvet Static', album: 'Rainy Window',
      year: 2025, genre: 'Lo-Fi', bpm: 76, key: 'D dorian', mood: 'Меланхолия', plays: 4103000, duration: 142,
      colors: ['#38bdf8', '#f59e0b'],
      description: 'Тёплые клавиши, винильный треск и дождь за окном.',
    }),
    T({
      id: 'sakura-breeze', cover: 'sakura', title: 'Sakura Breeze', artist: 'Hana Aoi', album: 'Petal Flow',
      year: 2024, genre: 'Chillhop', bpm: 84, key: 'E dorian', mood: 'Нежность', plays: 3350000, duration: 128,
      colors: ['#ff8fb3', '#fcd34d'],
      description: 'Кото, флейта и лепестки на воде.',
    }),
    T({
      id: 'deep-space', cover: 'space', title: 'Deep Space', artist: 'Orbital Echo', album: 'Gravity Well',
      year: 2023, genre: 'Deep House', bpm: 118, key: 'G minor', mood: 'Погружение', plays: 6780000, duration: 92,
      colors: ['#818cf8', '#22d3ee'],
      description: 'Глубокий грув, космические пэды и пульс четыре на четыре.',
    }),
    T({
      id: 'golden-hour', cover: 'golden', title: 'Golden Hour', artist: 'June & The Pines', album: 'Long Way Home',
      year: 2025, genre: 'Indie', bpm: 90, key: 'C major', mood: 'Тепло', plays: 2460000, duration: 120,
      colors: ['#f59e0b', '#fb7185'],
      description: 'Гитарные переливы и золотой свет перед закатом.',
    }),
    T({
      id: 'glass-garden', cover: 'glass', title: 'Glass Garden', artist: 'Mira Sol', album: 'Prism Flora',
      year: 2024, genre: 'Dream Pop', bpm: 88, key: 'A lydian', mood: 'Мечта', plays: 1930000, duration: 123,
      colors: ['#6ee7b7', '#c084fc'],
      description: 'Стеклянные цветы, воздушные пэды и мерцающие колокольчики.',
    }),
    T({
      id: 'static-bloom', cover: 'static', title: 'Static Bloom', artist: 'NULLWAVE', album: 'Glitchbotany',
      year: 2026, genre: 'IDM', bpm: 112, key: 'F minor', mood: 'Хаос', plays: 1520000, duration: 97,
      colors: ['#00e5ff', '#ff2ed1'],
      description: 'Глитчи, рваный ритм и цветок, который растёт из помех.',
    }),
  ];

  NP.getTrack = function (id) {
    if (!id) return null;
    return NP.TRACKS.find((t) => t.id === id) ||
      (NP.liveTracks || []).find((t) => t.id === id) ||
      (NP.localTracks || []).find((t) => t.id === id) || null;
  };

  NP.getTracks = function (ids) {
    return (ids || []).map((id) => NP.getTrack(id)).filter(Boolean);
  };

  NP.allTracks = function () {
    return NP.TRACKS.concat(NP.liveTracks || []).concat(NP.localTracks || []);
  };

  NP.getPlaylist = function (id) {
    const curated = (NP.CURATED_PLAYLISTS || []).find((p) => p.id === id);
    if (curated) return curated;
    const user = (NP.player && NP.player.state && NP.player.state.userPlaylists || []).find((p) => p.id === id);
    return user || null;
  };

  NP.playlistTracks = function (pl) {
    if (!pl) return [];
    return NP.getTracks(pl.trackIds);
  };

  NP.totalDuration = function (tracks) {
    return (tracks || []).reduce((s, t) => s + (t.duration || 0), 0);
  };

  NP.getAlbums = function () {
    const map = new Map();
    NP.allTracks().forEach((t) => {
      if (!t.album) return;
      if (!map.has(t.album)) map.set(t.album, { id: 'album-' + t.album.toLowerCase().replace(/\s+/g, '-'), title: t.album, artist: t.artist, year: t.year, cover: t.cover, colors: t.colors, genre: t.genre, tracks: [] });
      map.get(t.album).tracks.push(t);
    });
    return Array.from(map.values());
  };

  NP.getAlbum = function (id) {
    return NP.getAlbums().find((a) => a.id === id) || null;
  };

  NP.albumIdFor = function (track) {
    if (!track) return '';
    const albums = NP.getAlbums();
    const byTrack = albums.find((a) => a.tracks.some((t) => t.id === track.id));
    if (byTrack) return byTrack.id;
    if (!track.album) return '';
    const byMeta = albums.find((a) => a.title === track.album && a.artist === track.artist);
    return byMeta ? byMeta.id : '';
  };

  NP.likedTracks = function () {
    const liked = (NP.player && NP.player.state.liked) || [];
    return NP.getTracks(liked);
  };

  NP.recentTracks = function () {
    const hist = (NP.player && NP.player.state.history) || [];
    const seen = new Set();
    const out = [];
    hist.forEach((h) => { const t = NP.getTrack(h.id); if (t && !seen.has(t.id)) { seen.add(t.id); out.push(t); } });
    return out;
  };

  NP.genreTracks = function (genre) {
    if (!genre || genre === 'Все') return NP.TRACKS.slice();
    return NP.TRACKS.filter((t) => t.genre === genre);
  };

  NP.artistTracks = function (artist) {
    return NP.allTracks().filter((t) => t.artist === artist);
  };

  NP.coverFor = function (track) {
    return (track && (track.cover || track.artwork)) || 'assets/logo.svg?v=2';
  };
})();
