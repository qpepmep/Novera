/* Tishora bootstrap */
(function () {
  'use strict';
  const NP = window.NP;
  const U = NP.utils, $ = U.$;

  async function boot() {
    const note = $('#boot-note');
    const setNote = (s) => { if (note) note.textContent = s; };
    try {
      setNote('Подключаем сервисы…');
      NP.providers.init();

      setNote('Загружаем библиотеку…');
      await NP.player.init();

      if (location.search && (location.search.indexOf('code=') >= 0 || location.search.indexOf('error=') >= 0)) {
        setNote('Завершаем вход…');
        try { await NP.providers.oauthCallback(); } catch (e) { console.warn('[oauth callback]', e); }
      }

      setNote('Готовим оформление…');
      const bgCanvas = $('#bg-canvas');
      if (bgCanvas && NP.background) {
        NP.bg = new NP.background.Background(bgCanvas);
        NP.bg.setReduce(!!NP.player.state.reduceMotion);
        NP.bg.setTheme(NP.player.state.theme);
        NP.bg.setEnabled(!!NP.player.state.bgAnim);
      }

      setNote('Почти готово…');
      NP.ui.init();
      window.NP_APP = NP;

      setTimeout(() => {
        NP.ui.bootDone();
        if (NP.bg) { try { NP.bg.resize(); } catch (e) {} }
        if (NP.updater) { try { NP.updater.init(); } catch (e) { console.warn('[updater]', e); } }
        if (NP.bus) NP.bus.emit('app:ready');
      }, 420);
    } catch (err) {
      console.error('[boot]', err);
      if (note) note.textContent = 'Ошибка запуска: ' + ((err && err.message) || err);
      const app = $('#app');
      if (app) app.classList.remove('booting');
      NP.toast('Ошибка запуска', { type: 'error', sub: String((err && err.message) || err), duration: 8000 });
    }
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
