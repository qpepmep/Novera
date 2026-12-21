# -*- coding: utf-8 -*-
"""Smoke-test the packaged Novera.exe through WebView2 remote debugging (CDP).
Start the exe with NOVERA_REMOTE_DEBUG=9333 first, then run: python tools/uitest_webview.py
"""
import base64
import json
import os
import sys

from playwright.sync_api import sync_playwright

CDP = 'http://127.0.0.1:%s' % os.environ.get('NOVERA_CDP', '9333')
SHOTS = os.path.join(os.environ.get('TEMP', '.'), 'opencode', 'novera-shots')
os.makedirs(SHOTS, exist_ok=True)

with sync_playwright() as p:
    browser = p.chromium.connect_over_cdp(CDP)
    ctx = browser.contexts[0]
    pg = None
    for page in ctx.pages:
        if '127.0.0.1' in page.url:
            pg = page
    if not pg:
        raise SystemExit('no Novera page found: %r' % [x.url for x in ctx.pages])
    errors, warnings = [], []
    pg.on('console', lambda m: errors.append(m.text) if m.type == 'error' else (warnings.append(m.text) if m.type == 'warning' else None))
    pg.on('pageerror', lambda e: errors.append('PAGEERROR: ' + str(e)))
    cdp = ctx.new_cdp_session(pg)

    def shot(name):
        res = cdp.send('Page.captureScreenshot', {'format': 'png', 'captureBeyondViewport': False})
        path = os.path.join(SHOTS, name + '.png')
        with open(path, 'wb') as f:
            f.write(base64.b64decode(res['data']))
        return path

    def ev(js, arg=None):
        return pg.evaluate(js, arg) if arg is not None else pg.evaluate(js)

    ev("() => { try { NP.audio.pause(); } catch (e) {} try { if (NP.ui.closePalette) NP.ui.closePalette(true); } catch (e) {} return 1; }")
    pg.wait_for_timeout(300)
    print('url:', pg.url, '| title:', pg.title())
    print('env:', ev("() => ({ app: document.querySelector('#app').className, ua: (navigator.userAgent.match(/Edg\\/[\\d.]+/) || [''])[0], theme: document.documentElement.dataset.theme, vw: innerWidth, vh: innerHeight, dpr: devicePixelRatio, tracks: NP.TRACKS.length, audios: [...document.querySelectorAll('audio')].length })"))
    shot('wv-home')

    # --- playback through a real click on a track row in the "All tracks" list (home page)
    pg.evaluate("() => { location.hash = '#/library'; }")
    pg.wait_for_timeout(700)
    # open the "Треки" tab if present
    ev("() => { const b = document.querySelector('#view [data-action=\"lib-tab\"][data-tab=\"tracks\"]'); if (b) b.click(); return !!b; }")
    pg.wait_for_timeout(700)
    info = ev("() => { const r = document.querySelector('#view .track-row'); if (!r) return null; const b = r.querySelector('.tr-play, [data-action=\"play-row\"], button'); return { found: true, hasPlay: !!b, html: r.outerHTML.slice(0, 300) }; }")
    print('first row:', json.dumps(info, ensure_ascii=False)[:400])
    try:
        pg.locator('#view .track-row .tr-play').first.click(timeout=4000)
    except Exception as exc:
        print('click .tr-play failed:', exc)
        pg.locator('#view .track-row').first.click(timeout=4000)
    pg.wait_for_timeout(3200)
    st = ev("() => { const el = NP.audio.activeDeck().el; return { cur: NP.player.current() && NP.player.current().title, playing: NP.player.state.playing, t: el.currentTime, dur: el.duration, paused: el.paused, rs: el.readyState, src: el.currentSrc.split('/').pop(), vol: NP.audio.volume, ctx: !!(NP.audio.ctx), ctxState: NP.audio.ctx && NP.audio.ctx.state, app: document.querySelector('#app').className }; }")
    print('playback:', json.dumps(st, ensure_ascii=False))
    shot('wv-playing')
    # seek + visualizer check
    ev("() => { NP.player.seek(40); return 1; }")
    pg.wait_for_timeout(1500)
    st2 = ev("() => { const el = NP.audio.activeDeck().el; const c = document.querySelector('#pb-viz'); return { t: el.currentTime, paused: el.paused, cur: document.querySelector('#pb-time-cur').innerText, fill: document.querySelector('#pb-progress .slider-fill').style.width }; }")
    print('after seek(40):', st2)
    # --- визуализаторы в WebView2: все 4 режима должны рисовать в «Сейчас играет»
    viz = ev("""async () => {
      NP.ui.openNowPlaying();
      const out = { ver: NP.player.state.visualizerV, modes: [] };
      for (const m of ['columns', 'horizon', 'dots', 'mirror']) {
        NP.player.setVisualizer(m);
        await new Promise((r) => setTimeout(r, 750));
        const c = document.querySelector('#np-viz');
        const x = c.getContext('2d');
        const d = x.getImageData(0, 0, c.width, c.height).data;
        let lit = 0;
        for (let i = 3; i < d.length; i += 4) if (d[i] > 12) lit++;
        out.modes.push({ m, lit, w: c.width, h: c.height, label: ((document.querySelector('#np-viz-label') || {}).innerText || '').trim(), playing: !!NP.player.state.playing });
      }
      NP.player.setVisualizer('columns');
      await new Promise((r) => setTimeout(r, 700));
      return out;
    }""")
    print('visualizer:', json.dumps(viz, ensure_ascii=False))
    shot('wv-now-playing')
    assert viz['ver'] == 2 and len(viz['modes']) == 4 and all(m['lit'] > 500 and m['playing'] for m in viz['modes']), 'visualizers must draw in WebView2: %r' % (viz,)
    assert [m['label'] for m in viz['modes']] == ['Столбцы', 'Горизонт', 'Точки', 'Зеркало'], 'visualizer labels wrong: %r' % (viz,)
    ev("() => { NP.ui.closeNowPlaying(); return 1; }")
    pg.wait_for_timeout(500)
    # --- drawer / modal / theme / palette inside WebView2
    ev("() => { NP.ui.openThemeStudio(); return 1; }")
    pg.wait_for_timeout(1200)
    shot('wv-theme-studio')
    ev("() => { const b = document.querySelector('#modal-root [data-studio-theme=\"neon\"]'); if (b) b.click(); return !!b; }")
    pg.wait_for_timeout(800)
    print('theme after click:', ev("() => ({ attr: document.documentElement.dataset.theme, pill: document.querySelector('#theme-pill-name').innerText, activeCard: (document.querySelector('#modal-root .theme-card.active') || {}).dataset && document.querySelector('#modal-root .theme-card.active').dataset.studioTheme, modalOpen: document.querySelectorAll('#modal-root .modal').length })"))
    shot('wv-theme-neon')
    pg.keyboard.press('Escape'); pg.wait_for_timeout(500)
    pg.keyboard.press('Control+k'); pg.wait_for_timeout(700)
    print('palette:', ev("() => ({ open: !!NP.ui._paletteOpen, items: document.querySelectorAll('#palette-root .palette-item').length })"))
    # execute a palette theme command through real keyboard: type "neon" then press Enter twice? first item is search; select the theme via arrow down
    pg.keyboard.type('neon'); pg.wait_for_timeout(400)
    print('palette neon items:', ev("() => [...document.querySelectorAll('#palette-root .palette-item')].map(i => i.innerText.replace(/\\n/g, ' | ').slice(0, 48))"))
    pg.keyboard.press('Escape'); pg.wait_for_timeout(400)
    # restore
    ev("() => { NP.player.setTheme('aurora'); NP.audio.pause(); const m = document.querySelector('#modal-root .modal-backdrop'); if (m) m.remove(); return { theme: document.documentElement.dataset.theme, playing: NP.player.state.playing }; }")
    pg.wait_for_timeout(400)

    # --- desktop shell: built-in same-origin CORS proxy + Yandex OAuth card
    errors_before_shell = list(errors)
    ev("() => { location.hash = '#/integrations'; return 1; }")
    pg.wait_for_timeout(800)
    sh = ev("""async () => {
      const out = { localShell: !!NP.providers.localShell, ping: null, denied: null, upstream: null, yandexUrl: null, card: null };
      try { const r = await fetch('__novera/ping', { cache: 'no-store' }); out.ping = await r.json(); } catch (e) { out.ping = 'ERR ' + e; }
      try { const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://example.com/')); out.denied = r.status; } catch (e) { out.denied = 'ERR ' + e; }
      try {
        const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://api.music.yandex.net/account/status'), { headers: { Authorization: 'OAuth invalid-test-token', 'Accept-Language': 'ru' } });
        out.upstream = { status: r.status, type: r.type, body: (await r.text()).slice(0, 80) };
      } catch (e) { out.upstream = 'ERR ' + e; }
      try {
        const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://storage.mds.yandex.net/get-download-info/__novera_probe__'), { cache: 'no-store' });
        out.storage = { status: r.status, type: r.type, body: (await r.text()).slice(0, 120) };
      } catch (e) { out.storage = 'ERR ' + e; }
      out.yandexUrl = NP.providers.yandexUrl('/account/status');
      const c = document.querySelector('#prov-yandex');
      out.oldYandexApi = typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined';
      out.card = c ? { loginBtn: !!c.querySelector('[data-action="yandex-login"]'), syncBtn: !!c.querySelector('[data-action="sync-provider"][data-provider="yandex"]'), connected: c.classList.contains('connected'), clientInput: !!c.querySelector('[data-provider-field="clientId"]'), readonly: !!c.querySelector('.field.readonly'), hint: ((c.querySelector('.oauth-head small') || {}).innerText || '').trim(), link: (c.querySelector('.prov-actions a[href="https://ya.ru/device"]') || {}).href || '', tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim() } : null;
      try {
        const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://api.vk.ru/method/users.get?v=5.131'), { cache: 'no-store' });
        out.vkProxy = { status: r.status, type: r.type, body: (await r.text()).slice(0, 90) };
      } catch (e) { out.vkProxy = 'ERR ' + e; }
      const vc = document.querySelector('#prov-vk');
      out.vkCard = vc ? { name: ((vc.querySelector('.prov-title h2') || {}).innerText || '').trim(), token: !!vc.querySelector('[data-provider-field="token"]'), proxy: !!vc.querySelector('[data-provider-field="proxy"]'), tokenType: (vc.querySelector('[data-provider-field="token"]') || {}).type, btn: ((vc.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim() } : null;
      return out;
    }""")
    print('shell/proxy:', json.dumps(sh, ensure_ascii=False))
    assert sh['localShell'] and isinstance(sh['ping'], dict) and sh['ping'].get('app') == 'Novera', 'local shell not detected'
    assert sh['denied'] == 400, 'proxy must reject foreign hosts'
    assert isinstance(sh['upstream'], dict) and sh['upstream']['status'] in (401, 403) and sh['upstream']['type'] == 'basic', 'proxy did not pass through upstream response'
    assert '.yandex.net' in (sh['ping'].get('proxySuffixes') or []), 'proxy must allow *.yandex.net for Yandex download-info: %r' % (sh['ping'],)
    assert isinstance(sh['storage'], dict) and 'proxy: url not allowed' not in sh['storage']['body'], 'storage.mds.yandex.net must be allowed by the built-in proxy: %r' % (sh['storage'],)
    assert sh['yandexUrl'].startswith('__novera/proxy?url='), 'yandex API calls should go through the built-in proxy'
    # В профиле пользователя Яндекс уже может быть подключён — тогда вместо «Войти по коду» показывается «Синхронизировать».
    assert sh['card'] and (sh['card']['loginBtn'] or sh['card']['syncBtn']) and not sh['card']['clientInput'] and not sh['card']['readonly'], 'yandex device-flow card missing or legacy fields still present: %r' % sh['card']
    assert 'код' in sh['card']['hint'].lower() and 'ya.ru/device' in sh['card']['hint'].lower() and sh['card']['link'] == 'https://ya.ru/device', 'device-flow hint/link missing in exe: %r' % sh['card']
    assert not sh['oldYandexApi'] and 'код' in sh['card']['tag'].lower() and 'pkce' not in sh['card']['tag'].lower(), 'old PKCE code still present in exe'
    assert 'api.vk.ru' in (sh['ping'].get('proxy') or []) and 'api.vk.com' in (sh['ping'].get('proxy') or []), 'proxy must allow VK API hosts: %r' % (sh['ping'],)
    assert isinstance(sh['vkProxy'], dict) and sh['vkProxy']['status'] == 200, 'VK API must be reachable through the built-in proxy: %r' % (sh['vkProxy'],)
    assert sh['vkCard'] and sh['vkCard']['name'] == 'VK Музыка' and sh['vkCard']['token'] and sh['vkCard']['proxy'] and sh['vkCard']['tokenType'] == 'password', 'VK card missing in exe: %r' % (sh['vkCard'],)
    shot('wv-integrations')
    ev("() => { location.hash = '#/home'; return 1; }")
    pg.wait_for_timeout(500)
    shell_noise = errors[len(errors_before_shell):]
    print('shell console noise (expected for HTTP 400/401 checks):', json.dumps(shell_noise, ensure_ascii=False))
    errors[:] = errors_before_shell

    print('console errors:', json.dumps(errors, ensure_ascii=False))
    print('console warnings:', json.dumps(warnings[:8], ensure_ascii=False))
    browser.close()
