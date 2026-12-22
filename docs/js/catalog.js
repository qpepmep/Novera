/* Novera catalog helpers: tracks come only from connected services and local files */
(function () {
  'use strict';
  const NP = (window.NP = window.NP || {});

  /* Встроенного каталога больше нет: все треки — из подключённых сервисов или локальных файлов. */
  NP.TRACKS = [];

  NP.getTrack = function (id) {
    if (!id) return null;
    return (NP.liveTracks || []).find((t) => t.id === id) ||
      (NP.localTracks || []).find((t) => t.id === id) || null;
  };

  NP.getTracks = function (ids) {
    return (ids || []).map((id) => NP.getTrack(id)).filter(Boolean);
  };

  NP.allTracks = function () {
    return (NP.liveTracks || []).concat(NP.localTracks || []);
  };

  NP.getPlaylist = function (id) {
    const user = (NP.player && NP.player.state && NP.player.state.userPlaylists || []).find((p) => p.id === id);
    if (user) return user;
    for (const pid of ['spotify', 'yandex', 'soundcloud', 'vk']) {
      const st = NP.providers && NP.providers.state && NP.providers.state[pid];
      const hit = ((st && st.imported && st.imported.playlists) || []).find((p) => p.id === id);
      if (hit) return hit;
    }
    return null;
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

  NP.artistTracks = function (artist) {
    return NP.allTracks().filter((t) => t.artist === artist);
  };

  NP.coverFor = function (track) {
    return (track && (track.cover || track.artwork)) || 'assets/logo.svg?v=2';
  };
})();
