# -*- coding: utf-8 -*-
"""Smoke-test the packaged Tishora.exe through WebView2 remote debugging (CDP).

Start the exe with TISHORA_REMOTE_DEBUG=9333 first, then run:
    python -X utf8 tools/uitest_webview.py

Checks: frameless window (custom titlebar + pywebview window API), the
service gate (existing Yandex profile must pass it, empty profile must see it),
versions page, compact integrations, player/visualizers inside WebView2.
"""
import base64
import ctypes
import json
import os
import sys
from ctypes import wintypes

from playwright.sync_api import sync_playwright

CDP = 'http://127.0.0.1:%s' % os.environ.get('TISHORA_CDP', '9333')
MATCH = os.environ.get('TISHORA_WV_URL', '127.0.0.1')
SHOTS = os.path.join(os.environ.get('TEMP', '.'), 'opencode', 'tishora-shots')
os.makedirs(SHOTS, exist_ok=True)

with sync_playwright() as p:
    browser = p.chromium.connect_over_cdp(CDP)
    ctx = browser.contexts[0]
    pg = None
    for page in ctx.pages:
        if MATCH in page.url:
            pg = page
    if not pg:
        raise SystemExit('no Tishora page found: %r' % [x.url for x in ctx.pages])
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
        apiList: window.pywebview && window.pywebview.api ? Object.keys(window.pywebview.api) : [],
        gated: !!NP.ui.gated, gateHidden: document.querySelector('#gate').hidden, connected: NP.providers.connectedIds(),
        version: NP.APP_VERSION, tracks: NP.allTracks().length })""")
    print('env:', json.dumps(env, ensure_ascii=False))
    shot('wv-shell')
    assert env['localShell'] and 'shell-local' in env['shellClass'], 'exe must detect the local shell'
    assert env['titlebar'] and env['titlebar']['visible'] and env['titlebar']['h'] >= 30, 'frameless titlebar must be visible in exe'
    assert env['winBtns'] == ['win-minimize', 'win-maximize', 'win-close'], 'custom window buttons missing: %r' % (env['winBtns'],)
    assert env['api'] and 'vk_login' in env['apiList'] and 'spotify_login' in env['apiList'], 'pywebview window API must expose window_cmd, vk_login and spotify_login: %r' % (env['apiList'],)
    assert set(['update_check', 'update_status', 'update_download', 'update_install']) <= set(env['apiList']), 'pywebview API must expose update_* methods: %r' % (env['apiList'],)
    assert not env['dlBtnVisible'], 'web download button must be hidden inside the exe'
    assert env['version'] == '2.0.0' and env['gated'] == (not env['connected']), 'gate must match connected services'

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
        assert cards == ['yandex', 'vk', 'spotify'], 'gate cards wrong: %r' % (cards,)
        gate_text = ev("() => document.querySelector('#gate').innerText")
        assert 'SoundCloud' not in gate_text and '0 из 3' in gate_text, 'gate must show 3 services and no SoundCloud'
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
        releasesLink: [...document.querySelectorAll('#view a')].some(a => /Все выпуски/.test(a.innerText) && a.href.indexOf('github.com/qpepmep/Tishora/releases') > 0) })""")
    print('versions:', json.dumps(ver, ensure_ascii=False))
    shot('wv-versions')
    assert ver['title'] == 'Что нового' and '2.0.0' in ver['releases'] and '1.3.0' in ver['releases'] and '1.2.0' in ver['releases'] and '1.1.2' in ver['releases'] and '1.1.1' in ver['releases'] and '1.1.0' in ver['releases'] and '1.0.0' in ver['releases'], 'versions page broken: %r' % (ver,)
    assert not ver['dlVisible'] and ver['releasesLink'], 'exe should link to releases instead of downloading itself'

    # ---------------------------------------------------------------- auto-update (in-app)
    upd = ev("""() => { const s = NP.updater && NP.updater.snapshot; const c = document.querySelector('#update-chip');
        return { supported: !!(NP.updater && NP.updater.supported), phase: s ? s.phase : '', current: s ? s.current : '', latest: s ? s.latest : '',
                 chipHidden: !c || c.hidden, error: s ? (s.error || '') : '' }; }""")
    print('updater:', json.dumps(upd, ensure_ascii=False))
    assert upd['supported'], 'in-app updater must start inside Tishora.exe'
    assert upd['chipHidden'] and upd['phase'] not in ('available', 'downloading', 'ready', 'installing'), 'no newer release should be offered before publishing: %r' % (upd,)
    assert upd['current'] in ('2.0.0', ''), 'updater current version wrong: %r' % (upd,)
    ev("() => { NP.ui.openSettings(); return 1; }")
    wait(500)
    us = ev("""() => { const b = document.querySelector('#set-update'); if (!b) return null; const a = b.querySelector('.js-upd-action'); const c = b.querySelector('.js-upd-check');
        return { status: (b.querySelector('.js-upd-status') || {}).innerText || '', note: (b.querySelector('.js-upd-note') || {}).innerText || '',
                 checkVisible: !!(c && c.offsetParent), checkText: c ? c.innerText.trim() : '', actionHidden: !!(a && (a.hidden || !a.offsetParent)) }; }""")
    print('settings updater:', json.dumps(us, ensure_ascii=False))
    assert us and us['checkVisible'] and 'Проверить обновления' in us['checkText'] and us['actionHidden'] and 'GitHub' in us['note'], 'settings must have an «Обновления» section with the manual check: %r' % (us,)
    shot('wv-updater-settings')
    ev("() => { NP.closeAllModals(); return 1; }")
    wait(400)

    # ---------------------------------------------------------------- integrations page
    ev("() => { location.hash = '#/integrations'; return 1; }")
    wait(800)
    sh = ev("""async () => {
        const out = { ping: null, denied: null, cards: [...document.querySelectorAll('#view .prov-card')].map(c => c.id), features: document.querySelectorAll('#view .prov-features').length,
            steps: [...document.querySelectorAll('#view [data-action="provider-steps"]')].map(b => b.dataset.provider), yandexUrl: NP.providers.yandexUrl('/account/status'),
            card: null, vkCard: null, oldYandexApi: typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined' };
        try { const r = await fetch('__tishora/ping', { cache: 'no-store' }); out.ping = await r.json(); } catch (e) { out.ping = 'ERR ' + e; }
        try { const r = await fetch('__tishora/proxy?url=' + encodeURIComponent('https://example.com/')); out.denied = r.status; } catch (e) { out.denied = 'ERR ' + e; }
        try {
            const r = await fetch('__tishora/proxy?url=' + encodeURIComponent('https://api.music.yandex.net/account/status'), { headers: { Authorization: 'OAuth invalid-test-token', 'Accept-Language': 'ru' } });
            out.upstream = { status: r.status, type: r.type };
        } catch (e) { out.upstream = 'ERR ' + e; }
        const c = document.querySelector('#prov-yandex');
        out.card = c ? { loginBtn: !!c.querySelector('[data-action="yandex-login"]'), syncBtn: !!c.querySelector('[data-action="sync-provider"][data-provider="yandex"]'), connected: c.classList.contains('connected'), clientInput: !!c.querySelector('[data-provider-field="clientId"]'), tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim() } : null;
        const vc = document.querySelector('#prov-vk');
        const vkBtn = vc && vc.querySelector('[data-action="vk-login"]');
        const vkTok = vc && vc.querySelector('[data-provider-field="token"]');
        const vkDet = vc && vc.querySelector('details.prov-advanced');
        out.vkCard = vc ? { name: ((vc.querySelector('.prov-title h2') || {}).innerText || '').trim(), loginBtn: !!vkBtn, loginText: vkBtn ? vkBtn.innerText.trim() : '',
            token: !!vkTok, tokenType: vkTok ? vkTok.type : '', tokenInDetails: !!(vkTok && vkDet && vkDet.contains(vkTok)), detailsOpen: vkDet ? vkDet.open : null,
            oauthLink: !!vc.querySelector('a.vk-login-btn'), manualBtn: !!(vkDet && vkDet.querySelector('[data-action="connect-provider"]')) } : null;
        const sc = document.querySelector('#prov-spotify');
        const spTok = sc && sc.querySelector('[data-provider-field="token"]');
        const spDet = sc && sc.querySelector('details.prov-advanced');
        out.spotifyCard = sc ? { name: ((sc.querySelector('.prov-title h2') || {}).innerText || '').trim(), loginBtn: !!sc.querySelector('.spotify-login-btn[data-action="spotify-login"]'),
            loginText: ((sc.querySelector('.spotify-login-btn') || {}).innerText || '').trim(), clientInput: !!sc.querySelector('[data-provider-field="clientId"]'),
            redirect: ((sc.querySelector('.field.readonly code') || {}).innerText || '').trim(), copy: !!sc.querySelector('[data-action="copy-text"]'),
            token: !!spTok, tokenInDetails: !!(spTok && spDet && spDet.contains(spTok)), tokenType: spTok ? spTok.type : '',
            manualBtn: !!(spDet && spDet.querySelector('[data-action="connect-provider"]')), oldConnect: !!sc.querySelector('.prov-actions [data-action="connect-provider"]') } : null;
        return out;
    }""")
    print('shell/proxy:', json.dumps(sh, ensure_ascii=False))
    shot('wv-integrations')
    assert isinstance(sh['ping'], dict) and sh['ping'].get('app') == 'Tishora' and sh['ping'].get('shell') == 'frameless' and sh['ping'].get('vkLogin') is True and sh['ping'].get('spotifyLogin') is True, 'ping must report the frameless shell with VK and Spotify login: %r' % (sh['ping'],)
    assert sh['ping'].get('spotifyTest') == bool(os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test'), 'ping.spotifyTest must reflect the test stub flag: %r' % (sh['ping'],)
    assert sh['denied'] == 400, 'proxy must reject foreign hosts'
    assert isinstance(sh['upstream'], dict) and sh['upstream']['status'] in (401, 403) and sh['upstream']['type'] == 'basic', 'proxy must pass through the Yandex response'
    assert sh['cards'] == ['prov-yandex', 'prov-vk', 'prov-spotify'] and sh['features'] == 0, 'integrations must be 3 compact cards: %r' % (sh['cards'],)
    assert sh['steps'] == ['yandex', 'vk', 'spotify'], 'each service needs «Как подключить»'
    sp = sh['spotifyCard']
    assert sp and sp['name'] == 'Spotify' and sp['loginBtn'] and 'Войти через Spotify' in sp['loginText'], 'Spotify card must offer «Войти через Spotify» in exe: %r' % (sp,)
    assert sp['clientInput'] and sp['redirect'].endswith('/__tishora/spotify/callback') and sp['redirect'].startswith('http://127.0.0.1:'), 'Spotify card must show Client ID field and the exe loopback Redirect URI: %r' % (sp,)
    assert sp['copy'] and sp['token'] and sp['tokenInDetails'] and sp['tokenType'] == 'password' and sp['manualBtn'] and not sp['oldConnect'], 'Spotify card must keep access token as a collapsed fallback and no extra connect button: %r' % (sp,)
    assert sh['yandexUrl'].startswith('__tishora/proxy?url='), 'yandex API calls must use the built-in proxy'
    assert sh['card'] and (sh['card']['loginBtn'] or sh['card']['syncBtn']) and not sh['card']['clientInput'] and ('яндекс' in sh['card']['tag'].lower() or 'код' in sh['card']['tag'].lower()), 'yandex device-flow card wrong: %r' % (sh['card'],)
    assert not sh['oldYandexApi'], 'legacy Yandex PKCE API still present'
    assert sh['vkCard'] and sh['vkCard']['name'] == 'VK Музыка' and sh['vkCard']['loginBtn'] and 'Войти через VK' in sh['vkCard']['loginText'], 'VK card must offer «Войти через VK» in exe: %r' % (sh['vkCard'],)
    assert not sh['vkCard']['oauthLink'] and sh['vkCard']['token'] and sh['vkCard']['tokenType'] == 'password' and sh['vkCard']['tokenInDetails'] and sh['vkCard']['detailsOpen'] is False, 'manual VK token must stay as a collapsed fallback in exe: %r' % (sh['vkCard'],)
    assert sh['vkCard']['manualBtn'], 'VK manual token connect button missing in exe fallback'
    ev("() => { document.querySelector('#view #prov-vk [data-action=\"provider-steps\"]').click(); return 1; }")
    wait(450)
    st = ev("""() => { const m = document.querySelector('.steps-modal'); return m ? { title: (m.querySelector('h2') || {}).innerText || '', items: m.querySelectorAll('.prov-steps-list li').length,
        text: m.querySelector('.prov-steps-list') ? m.querySelector('.prov-steps-list').innerText : '', link: !!(m.querySelector('.steps-modal-links a')) } : null; }""")
    print('steps modal:', json.dumps(st, ensure_ascii=False))
    shot('wv-steps')
    assert st and st['title'] == 'Как подключить' and st['items'] >= 3 and 'окно входа VK' in st['text'] and not st['link'], 'VK steps modal in exe must describe the built-in login window: %r' % (st,)
    ev("() => { NP.closeAllModals(); return 1; }")
    wait(400)

    # ---------------------------------------------------------------- VK built-in login window (test hook)
    if os.environ.get('TISHORA_VK_AUTH_URL', '').strip():
        vk_before = ev("() => ({ had: NP.providers.connectedIds().indexOf('vk') >= 0, toasts: [...document.querySelectorAll('#toasts .toast')].length })")
        if vk_before['had']:
            print('VK login window test: skipped, VK is already connected in this profile')
        else:
            prep = ev("""() => {
                const P = NP.providers;
                window.__vkEvt = null; window.__vkErr = null;
                window.__vkOnEvt = (e) => { window.__vkEvt = e.detail; };
                window.addEventListener('tishora:vk-login', window.__vkOnEvt);
                window.__vkOrigSync = P.syncVk;
                P.syncVk = async function () {
                    this.state.vk.connected = true; this.state.vk.live = true; this.state.vk.error = null;
                    this.state.vk.user = { name: 'Тест VK', id: 777 };
                    this.vkUserId = 777;
                    const imported = { user: this.state.vk.user, tracks: [], playlists: [] };
                    this.setImported('vk', imported);
                    return imported;
                };
                location.hash = '#/integrations';
                return 1;
            }""")
            wait(600)
            before_pages = set(pg.url for pg in ctx.pages)
            click = ev("""() => { const b = document.querySelector('#view #prov-vk [data-action="vk-login"]');
                if (!b) return { ok: false }; b.click();
                return { ok: true, loading: b.classList.contains('is-loading'), disabled: b.disabled }; }""")
            print('VK login click:', click)
            assert click['ok'] and click['loading'] and click['disabled'], 'VK login button must enter loading state: %r' % (click,)
            child_url = None
            for _ in range(20):
                wait(250)
                for p2 in ctx.pages:
                    try:
                        u = p2.url
                    except Exception:
                        u = ''
                    if u and u not in before_pages and ('vk-test' in u or 'vk.ru' in u or 'vk.com' in u):
                        child_url = u
                        break
                if child_url:
                    break
            print('VK login window target:', child_url)
            try:
                pg.wait_for_function("() => !!window.__vkEvt", timeout=15000)
            except Exception as exc:
                print('  VK login event timeout:', exc)
            wait(700)
            vk_res = ev("""() => {
                const P = NP.providers;
                const out = { evt: window.__vkEvt, token: (P.cfg.vk || {}).token, connected: P.connectedIds(), live: !!(P.state.vk && P.state.vk.live),
                    stored: (() => { try { return (JSON.parse(localStorage.getItem('tishora.provider.vk') || '{}') || {}).token || ''; } catch (e) { return 'ERR ' + e; } })(),
                    gateHidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated,
                    toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')),
                    btn: (() => { const b = document.querySelector('#prov-vk [data-action="vk-login"]'); return b ? { loading: b.classList.contains('is-loading'), disabled: b.disabled } : null; })() };
                window.removeEventListener('tishora:vk-login', window.__vkOnEvt);
                P.syncVk = window.__vkOrigSync;
                try { P.disconnect('vk'); } catch (e) {}
                try { document.querySelector('#toasts').innerHTML = ''; } catch (e) {}
                return out;
            }""")
            print('VK login result:', json.dumps(vk_res, ensure_ascii=False))
            shot('wv-vk-login')
            assert vk_res['evt'] and vk_res['evt'].get('ok') is True and vk_res['evt'].get('token') == 'vk1.a.mock-token' and str(vk_res['evt'].get('userId')) == '777', 'VK login window must return the token: %r' % (vk_res,)
            assert vk_res['token'] == 'vk1.a.mock-token' and vk_res['stored'] == 'vk1.a.mock-token', 'VK login token must be saved and persisted: %r' % (vk_res,)
            assert 'vk' in vk_res['connected'] and vk_res['live'] and vk_res['gateHidden'] and not vk_res['gated'], 'VK login must connect VK and open the gate: %r' % (vk_res,)
            assert any('VK Музыка подключена' in t for t in vk_res['toasts']), 'VK login must show the success toast: %r' % (vk_res['toasts'],)
            assert vk_res['btn'] and not vk_res['btn']['loading'] and not vk_res['btn']['disabled'], 'VK login button must reset after login: %r' % (vk_res.get('btn'),)
            wait(600)
            assert ev("() => NP.providers.connectedIds().indexOf('vk') < 0"), 'VK test cleanup must disconnect the mock token'

            # Cancel flow: user closes the login window right away -> cancelled event, no connection, button reset.
            ev("""() => { window.__vkEvt = null; window.__vkOnEvt = (e) => { window.__vkEvt = e.detail; };
                window.addEventListener('tishora:vk-login', window.__vkOnEvt);
                document.querySelector('#toasts').innerHTML = '';
                document.querySelector('#view #prov-vk [data-action="vk-login"]').click();
                return 1; }""")
            user32 = ctypes.windll.user32
            hwnd = [0]

            @ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
            def _enum(h, lp):
                if user32.IsWindowVisible(h):
                    buf = ctypes.create_unicode_buffer(128)
                    user32.GetWindowTextW(h, buf, 128)
                    if buf.value == 'Вход в VK Музыка':
                        hwnd[0] = h
                return True

            for _ in range(40):
                if hwnd[0]:
                    break
                user32.EnumWindows(_enum, 0)
                if not hwnd[0]:
                    wait(50)
            assert hwnd[0], 'VK login window HWND not found'
            user32.PostMessageW(hwnd[0], 0x0010, 0, 0)  # WM_CLOSE, as the user pressing the window's X
            try:
                pg.wait_for_function("() => !!window.__vkEvt", timeout=8000)
            except Exception as exc:
                print('  VK cancel event timeout:', exc)
            wait(500)
            cancel_res = ev("""() => ({ evt: window.__vkEvt, toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')),
                btn: (() => { const b = document.querySelector('#prov-vk [data-action="vk-login"]'); return b ? { loading: b.classList.contains('is-loading'), disabled: b.disabled } : null; })(),
                connected: NP.providers.connectedIds() })""")
            print('VK cancel result:', json.dumps(cancel_res, ensure_ascii=False))
            assert cancel_res['evt'] and cancel_res['evt'].get('ok') is False and cancel_res['evt'].get('error') == 'cancelled', 'closing the VK login window must report cancelled: %r' % (cancel_res,)
            assert any('Вход через VK отменён' in t for t in cancel_res['toasts']), 'cancel toast missing: %r' % (cancel_res['toasts'],)
            assert cancel_res['btn'] and not cancel_res['btn']['loading'] and not cancel_res['btn']['disabled'], 'VK login button must reset after cancel: %r' % (cancel_res.get('btn'),)
            assert 'vk' not in cancel_res['connected'], 'cancelled VK login must not connect VK'
    else:
        print('VK login window test: skipped (set TISHORA_VK_AUTH_URL=test for the exe to run the local login stub)')

    # ---------------------------------------------------------------- Spotify built-in login window (test hook)
    if os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test':
        sp_before = ev("() => ({ had: NP.providers.connectedIds().indexOf('spotify') >= 0, test: !!(NP.providers.shellInfo && NP.providers.shellInfo.spotifyTest) })")
        assert sp_before['test'], 'Spotify test stub flag must be detected from ping: %r' % (sp_before,)
        if sp_before['had']:
            print('Spotify login window test: skipped, Spotify is already connected in this profile')
        else:
            ev("""() => {
                const P = NP.providers;
                window.__spEvt = null;
                window.__spOnEvt = (e) => { window.__spEvt = e.detail; };
                window.addEventListener('tishora:spotify-login', window.__spOnEvt);
                location.hash = '#/integrations';
                document.querySelector('#toasts').innerHTML = '';
                const i = document.querySelector('#view #prov-spotify [data-provider-field="clientId"]');
                i.value = 'test-client-id'; i.dispatchEvent(new Event('input', { bubbles: true }));
                return 1;
            }""")
            wait(700)
            before_pages = set(p.url for p in ctx.pages)
            click = ev("""() => { const b = document.querySelector('#view #prov-spotify [data-action="spotify-login"]');
                if (!b) return { ok: false }; b.click();
                return { ok: true, loading: b.classList.contains('is-loading'), disabled: b.disabled, client: (NP.providers.cfg.spotify || {}).clientId || '' }; }""")
            print('Spotify login click:', click)
            assert click['ok'] and click['loading'] and click['disabled'], 'Spotify login button must enter loading state: %r' % (click,)
            child_url = None
            for _ in range(16):
                wait(200)
                for p2 in ctx.pages:
                    try:
                        u = p2.url
                    except Exception:
                        u = ''
                    if u and u not in before_pages and ('spotify-test' in u or 'accounts.spotify.com' in u or 'spotify/callback' in u):
                        child_url = u
                        break
                if child_url:
                    break
            print('Spotify login window target:', child_url)
            try:
                pg.wait_for_function("() => !!window.__spEvt", timeout=25000)
            except Exception as exc:
                print('  Spotify login event timeout:', exc)
            wait(800)
            sp_res = ev("""() => {
                const P = NP.providers, cfg = P.cfg.spotify || {}, st = P.state.spotify || {}, imp = st.imported || {};
                const out = { evt: window.__spEvt, cfg: { clientId: cfg.clientId || '', accessToken: cfg.accessToken || '', refreshToken: cfg.refreshToken || '', manual: cfg.token || '', hasExpires: !!cfg.expiresAt },
                    connected: P.connectedIds(), live: !!st.live, tracks: (imp.tracks || []).length, playlists: (imp.playlists || []).map(x => [x.title, x.trackIds.length]),
                    user: st.user && st.user.name, pkce: !!NP.store.get('spotify.pkce', null), gateHidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated,
                    toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')),
                    btn: (() => { const b = document.querySelector('#view #prov-spotify [data-action="spotify-login"]'); return b ? { loading: b.classList.contains('is-loading'), disabled: b.disabled } : null; })() };
                return out;
            }""")
            print('Spotify login result:', json.dumps(sp_res, ensure_ascii=False))
            shot('wv-spotify-login')
            assert sp_res['evt'] and sp_res['evt'].get('ok') is True and sp_res['evt'].get('code') == 'test-code' and len(sp_res['evt'].get('state') or '') >= 8, 'Spotify login window must report code and state: %r' % (sp_res['evt'],)
            assert sp_res['cfg']['clientId'] == 'test-client-id' and sp_res['cfg']['accessToken'] == 'sp-test-access' and sp_res['cfg']['refreshToken'] == 'sp-test-refresh' and sp_res['cfg']['hasExpires'] and not sp_res['cfg']['manual'], 'Spotify PKCE tokens must be exchanged and stored: %r' % (sp_res['cfg'],)
            assert 'spotify' in sp_res['connected'] and sp_res['live'] and sp_res['gateHidden'] and not sp_res['gated'] and not sp_res['pkce'], 'Spotify login must connect, sync and open the gate: %r' % (sp_res,)
            assert sp_res['tracks'] == 227 and sp_res['playlists'] == [['Дорожная подборка', 105], ['Фокус', 2]] and sp_res['user'] == 'Тестовый слушатель', 'Spotify sync in exe must import liked tracks and playlists: %r' % (sp_res,)
            assert any('Spotify подключён' in t for t in sp_res['toasts']), 'Spotify login must show the success toast: %r' % (sp_res['toasts'],)
            assert sp_res['btn'] and not sp_res['btn']['loading'] and not sp_res['btn']['disabled'], 'Spotify login button must reset after login: %r' % (sp_res.get('btn'),)
            assert len(ctx.pages) == 1, 'Spotify login window must close after login: %r' % ([p.url for p in ctx.pages],)

            # Cancel flow: close the built-in Spotify window -> cancelled event, info toast, button reset, no connection.
            ev("""() => { NP.providers.disconnect('spotify'); window.__spEvt = null;
                document.querySelector('#toasts').innerHTML = ''; return 1; }""")
            wait(900)
            assert ev("() => !document.querySelector('#gate').hidden && NP.providers.connectedIds().length === 0"), 'disconnect must bring the gate back before Spotify cancel test'
            # The card is re-rendered after disconnect: put the Client ID back into the fresh field.
            ev("""() => { const i = document.querySelector('#view #prov-spotify [data-provider-field="clientId"]');
                if (i) { i.value = 'test-client-id'; i.dispatchEvent(new Event('input', { bubbles: true })); }
                const b = document.querySelector('#view #prov-spotify [data-action="spotify-login"]');
                if (b) b.click();
                return 1; }""")
            user32 = ctypes.windll.user32
            hwnd = [0]

            @ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
            def _enum_sp(h, lp):
                if user32.IsWindowVisible(h):
                    buf = ctypes.create_unicode_buffer(128)
                    user32.GetWindowTextW(h, buf, 128)
                    if buf.value == 'Вход в Spotify':
                        hwnd[0] = h
                return True

            for _ in range(80):
                if hwnd[0]:
                    break
                user32.EnumWindows(_enum_sp, 0)
                if not hwnd[0]:
                    wait(50)
            assert hwnd[0], 'Spotify login window HWND not found'
            user32.PostMessageW(hwnd[0], 0x0010, 0, 0)  # WM_CLOSE, as the user pressing the window's X
            try:
                pg.wait_for_function("() => !!window.__spEvt", timeout=10000)
            except Exception as exc:
                print('  Spotify cancel event timeout:', exc)
            wait(600)
            sp_cancel = ev("""() => ({ evt: window.__spEvt, toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')),
                btn: (() => { const b = document.querySelector('#view #prov-spotify [data-action="spotify-login"]'); return b ? { loading: b.classList.contains('is-loading'), disabled: b.disabled } : null; })(),
                connected: NP.providers.connectedIds(), pkce: !!NP.store.get('spotify.pkce', null), gated: !!NP.ui.gated })""")
            print('Spotify cancel result:', json.dumps(sp_cancel, ensure_ascii=False))
            assert sp_cancel['evt'] and sp_cancel['evt'].get('ok') is False and sp_cancel['evt'].get('error') == 'cancelled', 'closing the Spotify login window must report cancelled: %r' % (sp_cancel,)
            assert any('Вход через Spotify отменён' in t for t in sp_cancel['toasts']), 'Spotify cancel toast missing: %r' % (sp_cancel['toasts'],)
            assert sp_cancel['btn'] and not sp_cancel['btn']['loading'] and not sp_cancel['btn']['disabled'], 'Spotify login button must reset after cancel: %r' % (sp_cancel.get('btn'),)
            assert 'spotify' not in sp_cancel['connected'] and not sp_cancel['pkce'], 'cancelled Spotify login must not connect Spotify or leak pkce state: %r' % (sp_cancel,)
            ev("() => { window.removeEventListener('tishora:spotify-login', window.__spOnEvt); try { document.querySelector('#toasts').innerHTML = ''; } catch (e) {} return 1; }")
    else:
        print('Spotify login window test: skipped (set TISHORA_SPOTIFY_AUTH_URL=test for the exe to run the local login stub)')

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
