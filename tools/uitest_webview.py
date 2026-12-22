# -*- coding: utf-8 -*-
"""Smoke-test the packaged Novera.exe through WebView2 remote debugging (CDP).

Start the exe with NOVERA_REMOTE_DEBUG=9333 first, then run:
    python -X utf8 tools/uitest_webview.py

Checks: frameless window (custom titlebar + pywebview window API), the
service gate (existing Yandex profile must pass it, empty profile must see it),
versions page, compact integrations, player/visualizers inside WebView2.
"""
import base64
import json
import os
import sys

from playwright.sync_api import sync_playwright

CDP = 'http://127.0.0.1:%s' % os.environ.get('NOVERA_CDP', '9333')
MATCH = os.environ.get('NOVERA_WV_URL', '127.0.0.1')
SHOTS = os.path.join(os.environ.get('TEMP', '.'), 'opencode', 'novera-shots')
os.makedirs(SHOTS, exist_ok=True)

with sync_playwright() as p:
    browser = p.chromium.connect_over_cdp(CDP)
    ctx = browser.contexts[0]
    pg = None
    for page in ctx.pages:
        if MATCH in page.url:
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

    def wait(ms):
        pg.wait_for_timeout(ms)

    ev("() => { try { NP.audio.pause(); } catch (e) {} try { if (NP.ui.closePalette) NP.ui.closePalette(true); } catch (e) {} try { if (NP.ui.closeDrawer) { NP.ui._drawerTouched = true; NP.ui.closeDrawer(); } } catch (e) {} try { NP.closeAllModals(); } catch (e) {} try { if (NP.ui.closeNowPlaying) NP.ui.closeNowPlaying(); } catch (e) {} return 1; }")
    wait(400)

    # ---------------------------------------------------------------- shell
    env = ev("""() => ({ app: document.querySelector('#app').className, url: location.href, title: document.title, ua: (navigator.userAgent.match(/Edg\\/[\\d.]+/) || [''])[0],
        theme: document.documentElement.dataset.theme, vw: innerWidth, vh: innerHeight, dpr: devicePixelRatio,
        localShell: !!NP.providers.localShell, shellClass: document.documentElement.className,
        titlebar: (() => { const t = document.querySelector('#titlebar'); if (!t) return null; const r = t.getBoundingClientRect(); return { visible: !!t.offsetParent, w: Math.round(r.width), h: Math.round(r.height), top: Math.round(r.top) }; })(),
        winBtns: [...document.querySelectorAll('#titlebar .win-btn')].map(b => b.dataset.action),
        dlBtnVisible: !!document.querySelector('#topbar-download').offsetParent,
        api: !!(window.pywebview && window.pywebview.api && typeof window.pywebview.api.window_cmd === 'function'),
        gated: !!NP.ui.gated, gateHidden: document.querySelector('#gate').hidden, connected: NP.providers.connectedIds(),
        version: NP.APP_VERSION, tracks: NP.allTracks().length })""")
    print('env:', json.dumps(env, ensure_ascii=False))
    shot('wv-shell')
    assert env['localShell'] and 'shell-local' in env['shellClass'], 'exe must detect the local shell'
    assert env['titlebar'] and env['titlebar']['visible'] and env['titlebar']['h'] >= 30, 'frameless titlebar must be visible in exe'
    assert env['winBtns'] == ['win-minimize', 'win-maximize', 'win-close'], 'custom window buttons missing: %r' % (env['winBtns'],)
    assert env['api'], 'pywebview window API must be exposed'
    assert not env['dlBtnVisible'], 'web download button must be hidden inside the exe'
    assert env['version'] == '1.1.0' and env['gated'] == (not env['connected']), 'gate must match connected services'

    # Window state round-trip through the real frameless window (maximize -> restore).
    win_ok = ev("""async () => {
        const api = window.pywebview.api;
        const before = await api.window_cmd('state').catch(() => null);
        const r1 = await api.window_cmd('toggle-maximize');
        await new Promise((r) => setTimeout(r, 700));
        const maxed = { r: r1, cls: document.documentElement.classList.contains('win-maximized'), attr: document.documentElement.dataset.maximized || null };
        const r2 = await api.window_cmd('toggle-maximize');
        await new Promise((r) => setTimeout(r, 700));
        const normal = { r: r2, cls: document.documentElement.classList.contains('win-maximized') };
        return { before, maxed, normal };
    }""")
    print('window toggle:', json.dumps(win_ok, ensure_ascii=False))
    assert win_ok['maxed']['r'] and win_ok['maxed']['r'].get('ok') and win_ok['normal']['r'] and win_ok['normal']['r'].get('ok'), 'window_cmd toggle-maximize failed: %r' % (win_ok,)
    wait(400)

    # ---------------------------------------------------------------- gate / connected profile
    if env['gated']:
        print('profile is not connected: checking the gate screen')
        cards = ev("() => [...document.querySelectorAll('#gate-list .gate-card')].map(c => c.dataset.gate)")
        assert cards == ['yandex', 'vk', 'spotify', 'soundcloud'], 'gate cards wrong: %r' % (cards,)
        # Frameless titlebar must stay above the gate so the window can still be dragged/closed.
        top = ev("""() => { const b = document.querySelector('#titlebar [data-action="win-close"]'); const r = b.getBoundingClientRect();
            const el = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
            return { onTop: !!(el && el.closest('#titlebar')), gateTop: Math.round(document.querySelector('#gate').getBoundingClientRect().top),
                     gateHidden: document.querySelector('#gate').hidden, w: innerWidth, h: innerHeight }; }""")
        print('gate over titlebar:', json.dumps(top, ensure_ascii=False))
        assert top['onTop'] and top['gateTop'] >= 30, 'titlebar must stay usable above the gate: %r' % (top,)
        shot('wv-gate')
        pg.locator('#gate-list .gate-card[data-gate="yandex"]').click()
        wait(500)
        g = ev("() => { const m = document.querySelector('.gate-setup-modal'); return m ? { login: !!m.querySelector('#prov-yandex [data-action=\"yandex-login\"]'), token: !!m.querySelector('#prov-yandex [data-provider-field=\"token\"]'), steps: !!m.querySelector('[data-action=\"provider-steps\"]') } : null; }")
        print('gate yandex modal:', g)
        shot('wv-gate-yandex')
        assert g and g['login'] and g['token'] and g['steps'], 'gate must open the Yandex device-login form'
        pg.keyboard.press('Escape')
        wait(500)
        assert ev("() => !document.querySelector('.gate-setup-modal')"), 'gate modal must close'
        pg.keyboard.press('Space')
        wait(300)
        assert ev("() => !NP.player.state.playing && NP.player.state.queue.length === 0"), 'player must stay closed while gated'
    else:
        print('profile has connected services: gate passed ->', env['connected'])
        assert env['gateHidden'], 'gate must be hidden when a service is connected'
        shot('wv-home')

    # ---------------------------------------------------------------- versions page
    ev("() => { location.hash = '#/versions'; return 1; }")
    wait(700)
    ver = ev("""() => ({ title: (document.querySelector('#view .page-title') || {}).innerText || '', releases: [...document.querySelectorAll('#view .release')].map(r => ((r.querySelector('.release-ver b') || {}).innerText || '').trim()),
        dlVisible: [...document.querySelectorAll('#view a')].some(a => /Скачать приложение/.test(a.innerText) && a.offsetParent),
        releasesLink: [...document.querySelectorAll('#view a')].some(a => /Все выпуски/.test(a.innerText) && a.href.indexOf('github.com/qpepmep/Novera/releases') > 0) })""")
    print('versions:', json.dumps(ver, ensure_ascii=False))
    shot('wv-versions')
    assert ver['title'] == 'Что нового' and '1.1.0' in ver['releases'] and '1.0.0' in ver['releases'], 'versions page broken: %r' % (ver,)
    assert not ver['dlVisible'] and ver['releasesLink'], 'exe should link to releases instead of downloading itself'

    # ---------------------------------------------------------------- integrations page
    ev("() => { location.hash = '#/integrations'; return 1; }")
    wait(800)
    sh = ev("""async () => {
        const out = { ping: null, denied: null, cards: [...document.querySelectorAll('#view .prov-card')].map(c => c.id), features: document.querySelectorAll('#view .prov-features').length,
            steps: [...document.querySelectorAll('#view [data-action="provider-steps"]')].map(b => b.dataset.provider), yandexUrl: NP.providers.yandexUrl('/account/status'),
            card: null, vkCard: null, oldYandexApi: typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined' };
        try { const r = await fetch('__novera/ping', { cache: 'no-store' }); out.ping = await r.json(); } catch (e) { out.ping = 'ERR ' + e; }
        try { const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://example.com/')); out.denied = r.status; } catch (e) { out.denied = 'ERR ' + e; }
        try {
            const r = await fetch('__novera/proxy?url=' + encodeURIComponent('https://api.music.yandex.net/account/status'), { headers: { Authorization: 'OAuth invalid-test-token', 'Accept-Language': 'ru' } });
            out.upstream = { status: r.status, type: r.type };
        } catch (e) { out.upstream = 'ERR ' + e; }
        const c = document.querySelector('#prov-yandex');
        out.card = c ? { loginBtn: !!c.querySelector('[data-action="yandex-login"]'), syncBtn: !!c.querySelector('[data-action="sync-provider"][data-provider="yandex"]'), connected: c.classList.contains('connected'), clientInput: !!c.querySelector('[data-provider-field="clientId"]'), tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim() } : null;
        const vc = document.querySelector('#prov-vk');
        out.vkCard = vc ? { name: ((vc.querySelector('.prov-title h2') || {}).innerText || '').trim(), token: !!vc.querySelector('[data-provider-field="token"]'), tokenType: (vc.querySelector('[data-provider-field="token"]') || {}).type } : null;
        return out;
    }""")
    print('shell/proxy:', json.dumps(sh, ensure_ascii=False))
    shot('wv-integrations')
    assert isinstance(sh['ping'], dict) and sh['ping'].get('app') == 'Novera' and sh['ping'].get('shell') == 'frameless', 'ping must report the frameless shell: %r' % (sh['ping'],)
    assert sh['denied'] == 400, 'proxy must reject foreign hosts'
    assert isinstance(sh['upstream'], dict) and sh['upstream']['status'] in (401, 403) and sh['upstream']['type'] == 'basic', 'proxy must pass through the Yandex response'
    assert sh['cards'] == ['prov-yandex', 'prov-vk', 'prov-spotify', 'prov-soundcloud'] and sh['features'] == 0, 'integrations must be 4 compact cards: %r' % (sh['cards'],)
    assert sh['steps'] == ['yandex', 'vk', 'spotify', 'soundcloud'], 'each service needs «Как подключить»'
    assert sh['yandexUrl'].startswith('__novera/proxy?url='), 'yandex API calls must use the built-in proxy'
    assert sh['card'] and (sh['card']['loginBtn'] or sh['card']['syncBtn']) and not sh['card']['clientInput'] and ('яндекс' in sh['card']['tag'].lower() or 'код' in sh['card']['tag'].lower()), 'yandex device-flow card wrong: %r' % (sh['card'],)
    assert not sh['oldYandexApi'], 'legacy Yandex PKCE API still present'
    assert sh['vkCard'] and sh['vkCard']['name'] == 'VK Музыка' and sh['vkCard']['token'] and sh['vkCard']['tokenType'] == 'password', 'VK card missing: %r' % (sh['vkCard'],)
    ev("() => { document.querySelector('#view #prov-vk [data-action=\"provider-steps\"]').click(); return 1; }")
    wait(450)
    st = ev("() => { const m = document.querySelector('.steps-modal'); return m ? { title: (m.querySelector('h2') || {}).innerText || '', items: m.querySelectorAll('.prov-steps-list li').length } : null; }")
    print('steps modal:', st)
    shot('wv-steps')
    assert st and st['title'] == 'Как подключить' and st['items'] >= 3, 'steps modal missing in exe: %r' % (st,)
    ev("() => { NP.closeAllModals(); return 1; }")
    wait(400)

    # ---------------------------------------------------------------- player (only with a connected service)
    if not env['gated']:
        ev("() => { location.hash = '#/library'; return 1; }")
        wait(700)
        ev("() => { const b = document.querySelector('#view [data-action=\"lib-tab\"][data-tab=\"tracks\"]'); if (b) b.click(); return !!b; }")
        wait(700)
        rows = ev("() => [...document.querySelectorAll('#view .track-row')].map(r => (r.querySelector('.tr-title') || {}).innerText || '').slice(0, 80)")
        print('library rows:', len(rows), rows[:4])
        if rows:
            try:
                pg.locator('#view .track-row').first.click(timeout=5000)
            except Exception as exc:
                print('row click failed:', exc)
            wait(3500)
            stp = ev("() => { const el = NP.audio.activeDeck().el; return { cur: NP.player.current() && NP.player.current().title, playing: NP.player.state.playing, t: el.currentTime, dur: isFinite(el.duration) ? el.duration : null, paused: el.paused, rs: el.readyState, src: (el.currentSrc || '').split('/').pop().slice(0, 60), queue: NP.player.state.queue.length }; }")
            print('playback:', json.dumps(stp, ensure_ascii=False))
            shot('wv-playing')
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
                    out.modes.push({ m, lit, label: ((document.querySelector('#np-viz-label') || {}).innerText || '').trim() });
                }
                NP.player.setVisualizer('columns');
                return out;
            }""")
            print('visualizer:', json.dumps(viz, ensure_ascii=False))
            shot('wv-now-playing')
            ev("() => { NP.ui.closeNowPlaying(); return 1; }")
            wait(500)
            assert viz['ver'] == 2 and all(m['lit'] > 500 for m in viz['modes']), 'visualizers must draw in WebView2: %r' % (viz,)
            assert [m['label'] for m in viz['modes']] == ['Столбцы', 'Горизонт', 'Точки', 'Зеркало'], 'visualizer labels wrong: %r' % (viz,)
        else:
            print('library has no tracks locally — skipping playback (press «Синхронизировать» on the services page)')

    ev("() => { NP.player.setTheme('aurora'); NP.audio.pause(); try { NP.closeAllModals(); } catch (e) {} location.hash = '#/home'; return 1; }")
    wait(500)

    print('console errors:', json.dumps(errors[-10:], ensure_ascii=False))
    print('console warnings:', json.dumps(warnings[:8], ensure_ascii=False))
    print('WEBVIEW RESULT: OK')
    browser.close()
