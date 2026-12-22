# -*- coding: utf-8 -*-
"""UI smoke tests for the Novera web app (Playwright + Chrome).

Run against the dev server:  python -X utf8 tools/serve.py docs 4173
then:  $env:NOVERA_URL='http://127.0.0.1:4173/'; python -X utf8 tools/uitest.py

Scenarios: gate (no service connected, player is closed), vk (mocked VK Music:
connect, playback, search, disconnect -> gate returns), misc (palette, themes,
settings/profile modals, shell-less web chrome).
"""
import base64
import json
import math
import os
import struct
import sys
import urllib.parse

from playwright.sync_api import sync_playwright

URL = os.environ.get('NOVERA_URL', 'http://127.0.0.1:4173/')
SHOTS = os.path.join(os.environ.get('TEMP', '.'), 'opencode', 'novera-shots')
os.makedirs(SHOTS, exist_ok=True)


def wav_bytes(seconds=10.0, freq=440.0, sr=22050):
    """Tiny mono PCM WAV so mocked streams are real playable audio."""
    n = int(seconds * sr)
    frames = bytearray()
    for i in range(n):
        v = int(9000 * math.sin(2 * math.pi * freq * i / sr))
        frames += struct.pack('<h', v)
    data = bytes(frames)
    hdr = b'RIFF' + struct.pack('<I', 36 + len(data)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 1, sr, sr * 2, 2, 16) + b'data' + struct.pack('<I', len(data))
    return hdr + data


class Session:
    def __init__(self, pg, cdp):
        self.pg = pg
        self.cdp = cdp
        self.errors = []
        self.warnings = []
        pg.on('console', self._on_console)
        pg.on('pageerror', lambda e: self.errors.append('PAGEERROR: ' + str(e)))
        pg.on('response', lambda r: self.warnings.append('HTTP %d: %s' % (r.status, r.url)) if r.status >= 400 else None)

    def _on_console(self, m):
        if m.type == 'error':
            self.errors.append(m.text)
        elif m.type == 'warning':
            self.warnings.append(m.text)

    def clear_logs(self):
        self.errors = []
        self.warnings = []

    def boot(self, hash_='#/home'):
        self.pg.goto(URL + hash_)
        self.pg.wait_for_selector('#app:not(.booting)', timeout=20000)
        self.pg.wait_for_timeout(900)

    def reset(self):
        """Wipe local storage + local files and reload."""
        self.pg.evaluate("""() => new Promise((resolve) => {
            try { localStorage.clear(); } catch (e) {}
            try {
              const req = indexedDB.open('novera-files', 1);
              req.onupgradeneeded = () => { try { req.result.createObjectStore('files', { keyPath: 'id' }); } catch (e) {} };
              req.onsuccess = () => { try { const db = req.result; const tx = db.transaction('files', 'readwrite'); tx.objectStore('files').clear(); tx.oncomplete = () => { try { db.close(); } catch (e) {} resolve(1); }; tx.onerror = () => resolve(1); } catch (e) { resolve(1); } };
              req.onerror = () => resolve(1);
            } catch (e) { resolve(1); }
            setTimeout(() => resolve(1), 1500);
        })""")
        self.pg.reload()
        self.pg.wait_for_selector('#app:not(.booting)', timeout=20000)
        self.pg.wait_for_timeout(1000)

    def go(self, hash_, wait=550):
        self.ev("(h) => { location.hash = h; return 1; }", hash_)
        self.pg.wait_for_timeout(wait)

    def shot(self, name):
        res = self.cdp.send('Page.captureScreenshot', {'format': 'png', 'captureBeyondViewport': False})
        path = os.path.join(SHOTS, name + '.png')
        with open(path, 'wb') as f:
            f.write(base64.b64decode(res['data']))
        return path

    def ev(self, js, arg=None):
        return self.pg.evaluate(js, arg) if arg is not None else self.pg.evaluate(js)

    def wait(self, ms):
        self.pg.wait_for_timeout(ms)

    def toasts(self):
        return self.ev("() => [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 160))")

    def clear_toasts(self):
        self.ev("() => { const t = document.querySelector('#toasts'); if (t) t.innerHTML = ''; return 1; }")

    def dump(self, label):
        if self.errors or self.warnings:
            print('  [%s] errors=%s warnings=%s' % (label, json.dumps(self.errors, ensure_ascii=False), json.dumps(self.warnings[:5], ensure_ascii=False)))
        else:
            print('  [%s] clean' % label)
        self.clear_logs()


def check(cond, msg):
    if not cond:
        print('  !! FAIL: ' + msg)
        raise AssertionError(msg)


def route_json(route, payload, status=200):
    route.fulfill(status=status, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'application/json; charset=utf-8'},
                  body=json.dumps(payload, ensure_ascii=False))


def scenario_gate(s):
    """No service connected: gate overlay on top, player fully blocked, no demo music."""
    print('== gate ==')
    pg = s.pg
    g = s.ev("""() => { const gate = document.querySelector('#gate'); const r = gate.getBoundingClientRect();
        return { hidden: gate.hidden, gated: !!NP.ui.gated, cards: [...document.querySelectorAll('#gate-list .gate-card')].map(c => c.dataset.gate),
                 w: Math.round(r.width), h: Math.round(r.height), vw: innerWidth, vh: innerHeight,
                 tracks: NP.allTracks().length, legacy: (NP.TRACKS || []).length, queue: NP.player.state.queue.length,
                 playing: !!NP.player.state.playing, gateZ: getComputedStyle(gate).zIndex, hasDemo: !!(NP.CURATED_PLAYLISTS || NP.GENRES || NP.PROVIDERS_META.demo) }; }""")
    print('  gate:', json.dumps(g, ensure_ascii=False))
    check(not g['hidden'] and g['gated'], 'gate must be visible when no service connected')
    check(g['cards'] == ['yandex', 'vk', 'spotify', 'soundcloud'], 'gate must list 4 real services: %r' % (g['cards'],))
    check(g['w'] >= g['vw'] - 1 and g['h'] >= g['vh'] - 1, 'gate must cover the whole app viewport')
    check(g['tracks'] == 0 and g['legacy'] == 0 and not g['hasDemo'], 'demo catalogue must be removed')
    s.shot('gate-home')

    # Player controls (DOM clicks bypassing the overlay) and hotkeys must not start playback.
    s.ev("() => { document.querySelector('#pb-play').click(); document.querySelector('#pb-cover-btn').click(); document.querySelector('[data-action=\"toggle-queue\"]').click(); return 1; }")
    pg.keyboard.press('Space'); pg.keyboard.press('KeyN'); pg.keyboard.press('KeyF')
    pg.wait_for_timeout(350)
    st = s.ev("() => ({ playing: !!NP.player.state.playing, queue: NP.player.state.queue.length, npOpen: !!NP.ui.nowPlayingOpen, playing2: document.querySelector('#nowplaying').classList.contains('open'), drawer: document.querySelector('#drawer').className })")
    print('  blocked controls:', json.dumps(st, ensure_ascii=False))
    check(not st['playing'] and st['queue'] == 0 and not st['npOpen'] and not st['playing2'], 'player and hotkeys must be blocked by the gate')
    s.ev("() => { NP.player.toggle(); NP.ui.openNowPlaying(); window.__g = NP.ui.guardGate(); return 1; }")
    s.wait(300)
    check(s.ev("() => window.__g === true && !NP.player.state.playing && !NP.ui.nowPlayingOpen && NP.player.state.queue.length === 0"), 'player API must refuse to play while gated')

    # Home is a service-aware dashboard.
    home = s.ev("() => ({ tiles: [...document.querySelectorAll('#view .svc-tile')].map(t => t.dataset.provider), sub: (document.querySelector('#view .hero-sub') || {}).innerText || '', actions: [...document.querySelectorAll('#view .hero-actions a, #view .hero-actions button')].map(a => a.innerText.trim()) })")
    print('  home:', json.dumps(home, ensure_ascii=False)[:260])
    check(home['tiles'] == ['yandex', 'vk', 'spotify', 'soundcloud'], 'home must show 4 service tiles')
    check(any('Подключить сервис' in a for a in home['actions']), 'home CTA must invite to connect a service')

    # Gate card opens the same provider form in a modal.
    pg.locator('#gate-list .gate-card[data-gate="vk"]').click()
    pg.wait_for_timeout(450)
    modal = s.ev("""() => { const m = document.querySelector('.gate-setup-modal'); if (!m) return null;
        const a = m.querySelector('#prov-vk a.vk-login-btn');
        return { card: !!m.querySelector('#prov-vk.prov-card'), token: !!m.querySelector('[data-provider-field="token"]'), steps: !!m.querySelector('[data-action="provider-steps"]'),
                 vkLink: a ? { href: a.getAttribute('href'), target: a.getAttribute('target'), rel: a.getAttribute('rel') || '', text: a.innerText.trim() } : null }; }""")
    print('  gate modal:', modal)
    check(modal and modal['card'] and modal['token'] and modal['steps'], 'gate card must open working provider form')
    check(modal['vkLink'] and 'oauth.vk.com/authorize' in modal['vkLink']['href'] and 'client_id=6767438' in modal['vkLink']['href']
          and modal['vkLink']['target'] == '_blank' and 'noopener' in modal['vkLink']['rel'] and 'Войти через VK' in modal['vkLink']['text'],
          'VK card must offer a «Войти через VK» OAuth link in the web version: %r' % (modal.get('vkLink'),))
    pg.keyboard.press('Escape')
    pg.wait_for_timeout(450)
    check(s.ev("() => !document.querySelector('.gate-setup-modal')"), 'Escape must close the gate setup modal')

    # Versions page: current release, history, download button.
    s.go('#/versions', 650)
    ver = s.ev("""() => ({ title: (document.querySelector('#view .page-title') || {}).innerText || '', releases: [...document.querySelectorAll('#view .release')].map(r => ((r.querySelector('.release-ver b') || {}).innerText || '').trim()),
        current: ((document.querySelector('#view .release.current .release-ver b') || {}).innerText || '').trim(), changes: document.querySelectorAll('#view .release.current .release-list li').length,
        dl: [...document.querySelectorAll('#view a')].filter(a => /Скачать приложение/.test(a.innerText)).map(a => a.href), dlVisible: [...document.querySelectorAll('#view a')].some(a => /Скачать приложение/.test(a.innerText) && a.offsetParent) })""")
    print('  versions:', json.dumps(ver, ensure_ascii=False))
    check(ver['title'] == 'Что нового' and '1.2.0' in ver['releases'] and '1.1.2' in ver['releases'] and '1.1.1' in ver['releases'] and '1.1.0' in ver['releases'] and '1.0.0' in ver['releases'] and ver['current'] == '1.2.0', 'versions page must list 1.2.0 (current), 1.1.2, 1.1.1, 1.1.0 and 1.0.0')
    check(ver['changes'] >= 3 and ver['dlVisible'] and ver['dl'] and ver['dl'][0].endswith('/releases/latest/download/Novera.exe'), 'web versions page must offer the exe download')
    s.shot('gate-versions')

    # Top bar download button with version (web only) + no native titlebar in browser.
    top = s.ev("() => { const a = document.querySelector('#topbar-download'); return { visible: !!(a && a.offsetParent), href: a && a.href, text: a ? a.innerText.replace(/\\n/g, ' ') : '', titlebar: !!document.querySelector('#titlebar').offsetParent, shellLocal: !!NP.providers.localShell }; }")
    print('  topbar:', json.dumps(top, ensure_ascii=False))
    check(top['visible'] and top['href'].endswith('/releases/latest/download/Novera.exe') and 'Скачать приложение' in top['text'] and '1.2.0' in top['text'], 'web top bar must show «Скачать приложение» with version')
    check(not top['titlebar'] and not top['shellLocal'], 'native titlebar must be hidden in the web version')

    # Integrations: exactly 4 compact cards + «Как подключить» modal.
    s.go('#/integrations', 650)
    integ = s.ev("""() => ({ cards: [...document.querySelectorAll('#view .prov-card')].map(c => c.id), features: document.querySelectorAll('#view .prov-features').length, inlineSteps: document.querySelectorAll('#view .prov-steps').length,
        stepsBtns: [...document.querySelectorAll('#view [data-action="provider-steps"]')].map(b => b.dataset.provider), fine: document.querySelectorAll('#view .fine-print').length,
        heights: [...document.querySelectorAll('#view .prov-card')].map(c => Math.round(c.getBoundingClientRect().height)) })""")
    print('  integrations:', json.dumps(integ, ensure_ascii=False))
    check(integ['cards'] == ['prov-yandex', 'prov-vk', 'prov-spotify', 'prov-soundcloud'], 'integrations page must show 4 services only: %r' % (integ['cards'],))
    check(integ['features'] == 0 and integ['stepsBtns'] == ['yandex', 'vk', 'spotify', 'soundcloud'], 'each service needs a compact card with «Как подключить» button')
    s.ev("() => { document.querySelector('#view #prov-spotify [data-action=\"provider-steps\"]').click(); return 1; }")
    pg.wait_for_timeout(450)
    steps = s.ev("() => { const m = document.querySelector('.steps-modal'); return m ? { title: (m.querySelector('h2') || {}).innerText || '', items: m.querySelectorAll('.prov-steps-list li').length, link: (m.querySelector('.steps-modal-links a') || {}).href || '' } : null; }")
    print('  steps modal:', json.dumps(steps, ensure_ascii=False))
    check(steps and steps['title'] == 'Как подключить' and steps['items'] >= 3 and 'spotify.com' in steps['link'], 'steps modal must explain connection + link to service')
    s.ev("() => { const b = document.querySelector('.steps-modal [data-action=\"provider-close-steps\"]'); if (b) b.click(); return 1; }")
    pg.wait_for_timeout(400)
    check(s.ev("() => !document.querySelector('.steps-modal')"), 'steps modal must close by «Понятно»')
    s.shot('gate-integrations')

    # Other routes stay alive while gated, with friendly empty states and no horizontal overflow.
    for name, h in [('library', '#/library'), ('liked', '#/liked'), ('local', '#/local'), ('recent', '#/recent'), ('search', '#/search?q=music'), ('playlist', '#/playlist/for-you'), ('album', '#/album/x'), ('artist', '#/artist/x'), ('notfound', '#/nope')]:
        s.go(h, 700 if name == 'search' else 500)
        info = s.ev("() => { const v = document.querySelector('#view'); return { len: v.innerText.length, over: v.scrollWidth > v.clientWidth + 2 }; }")
        print('  route %-8s len=%s overflow=%s' % (name, info['len'], info['over']))
        check(info['len'] > 30, 'route %s rendered empty' % name)
        check(not info['over'], 'route %s has horizontal overflow' % name)
    s.go('#/home', 500)
    s.dump('gate')


def scenario_vk(s):
    """VK Music (mocked API): connect from the gate, play, search, disconnect -> gate is back."""
    print('== vk ==')
    pg = s.pg
    WAV = wav_bytes(12.0)
    mock = {'calls': []}

    def raw_audio(aid, title, url, owner=777, artist='Артист VK'):
        return {'id': aid, 'owner_id': owner, 'artist': artist, 'title': title, 'duration': 12, 'url': url, 'access_key': 'key%d' % aid,
                'thumb': {'photo_270': 'https://sun9.vk.test/%d-270.jpg' % aid}, 'album': {'id': 1, 'owner_id': owner, 'title': 'Альбом VK', 'access_key': 'albkey'}}

    audios = {101: raw_audio(101, 'Первый трек', 'https://cs1.vk.test/mock/track1.wav'),
              102: raw_audio(102, 'Закрытый трек', 'https://cs1.vk.test/s/v1/ac/audio_api_unavailable.mp3'),
              103: raw_audio(103, 'Третий трек', 'https://cs1.vk.test/mock/track3.wav'),
              105: raw_audio(105, 'Найденный трек', 'https://cs1.vk.test/mock/track5.wav')}
    playlist = {'id': 10, 'owner_id': 777, 'type': 'playlist', 'title': 'Мой VK плейлист', 'description': 'Из теста', 'count': 2,
                'photo': {'photo_300': 'https://sun9.vk.test/pl300.jpg'}, 'access_key': 'plkey',
                'original': {'playlist_id': 10, 'owner_id': 777, 'access_key': 'plkey'}}

    def on_api(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': '*', 'Access-Control-Allow-Methods': 'GET, OPTIONS'})
            return
        u = urllib.parse.urlparse(req.url)
        qs = urllib.parse.parse_qs(u.query)
        method = u.path.rsplit('/', 1)[-1]
        mock['calls'].append({'method': method, 'v': (qs.get('v') or [''])[0], 'token': (qs.get('access_token') or [''])[0]})
        if method == 'users.get':
            route_json(route, {'response': [{'id': 777, 'first_name': 'Иван', 'last_name': 'Тестов', 'photo_100': 'https://sun9.vk.test/ava.jpg'}]})
        elif method == 'catalog.getAudio':
            route_json(route, {'response': {'catalog': {'default_section': 'sec_music', 'sections': [{'id': 'sec_music', 'title': 'Для вас', 'url': ''}]},
                                            'audios': [audios[101], audios[102]], 'playlists': [playlist]}})
        elif method == 'catalog.getSection':
            route_json(route, {'response': {'section': {'id': 'sec_music', 'title': 'Для вас', 'url': '', 'blocks': [], 'next_from': None}, 'audios': [audios[102], audios[103]], 'playlists': []}})
        elif method == 'execute.getPlaylist':
            route_json(route, {'response': {'count': 2, 'items': [audios[101], audios[103]]}})
        elif method == 'audio.search':
            route_json(route, {'response': {'count': 2, 'items': [audios[103], audios[105]]}})
        elif method == 'audio.getById':
            route_json(route, {'response': [audios[101]]})
        elif method == 'audio.getPlaylists':
            route_json(route, {'response': {'count': 1, 'items': [playlist]}})
        elif method == 'audio.get':
            route_json(route, {'response': {'count': 2, 'items': [audios[101], audios[103]]}})
        else:
            route_json(route, {'error': {'error_code': 3, 'error_msg': 'Unknown method passed: ' + method}})

    def on_stream(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'range', 'Access-Control-Allow-Methods': 'GET, HEAD, OPTIONS'})
            return
        rng = req.headers.get('range')
        start, end = 0, len(WAV) - 1
        status = 200
        hdrs = {'Access-Control-Allow-Origin': '*', 'Content-Type': 'audio/wav', 'Accept-Ranges': 'bytes'}
        if rng and rng.startswith('bytes='):
            a, _, b = rng[6:].partition('-')
            start = int(a) if a else 0
            end = int(b) if b else end
            status = 206
            hdrs['Content-Range'] = 'bytes %d-%d/%d' % (start, end, len(WAV))
        hdrs['Content-Length'] = str(end - start + 1)
        route.fulfill(status=status, headers=hdrs, body=WAV[start:end + 1])

    pg.route('https://api.vk.ru/method/**', on_api)
    pg.route('https://cs1.vk.test/**', on_stream)
    pg.route('https://sun9.vk.test/**', lambda r: r.fulfill(status=200, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'image/png'},
                                                             body=base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==')))

    # Connect straight from the gate overlay.
    pg.locator('#gate-list .gate-card[data-gate="vk"]').click()
    pg.wait_for_timeout(450)
    # Web card: primary OAuth link, «paste the link» field, manual token fallback hidden in details.
    login = s.ev("""() => { const c = document.querySelector('.gate-setup-modal #prov-vk'); const a = c && c.querySelector('a.vk-login-btn'); const f = c && c.querySelector('[data-provider-field="token"]');
        const lab = f && f.closest('label'); const det = c && c.querySelector('details.prov-advanced');
        return { link: a ? { href: a.getAttribute('href'), target: a.getAttribute('target'), rel: a.getAttribute('rel') || '', text: a.innerText.trim() } : null,
                 label: lab ? ((lab.querySelector('.field-label') || {}).innerText || '').trim() : '', tokenType: f ? f.type : '', detailsOpen: det ? det.open : null,
                 metaLink: (NP.PROVIDERS_META.vk || {}).link || '', authUrl: NP.VK_AUTH_URL || '', hint: ((c && c.querySelector('.prov-hint')) || {}).innerText || '',
                 engineBtn: !!(c && c.querySelector('[data-action="vk-login"]')), manualBtn: !!(c && c.querySelector('[data-action="connect-provider"]')),
                 metaAll: JSON.stringify(NP.PROVIDERS_META.vk || {}) }; }""")
    print('  vk web login:', json.dumps(login, ensure_ascii=False))
    auth_href = login['link']['href'] if login['link'] else ''
    check(login['link'] and auth_href == login['authUrl'] and 'client_id=6767438' in auth_href and 'response_type=token' in auth_href
          and 'blank.html' in auth_href and 'audio' in auth_href and 'offline' in auth_href, 'VK auth link must use the VK OAuth implicit flow: %r' % (login['link'],))
    check(login['link']['target'] == '_blank' and 'noopener' in login['link']['rel'] and 'Войти через VK' in login['link']['text'], 'VK login link must open a new tab safely: %r' % (login['link'],))
    check('Ссылка после входа' in login['label'] and login['tokenType'] == 'password' and login['detailsOpen'] is False, 'VK web card must ask for the link after login and hide advanced fields: %r' % (login,))
    check('скопируйте' in login['hint'].lower() and login['manualBtn'] and not login['engineBtn'], 'VK web card must explain the link copy step and keep manual connect: %r' % (login,))
    check(login['metaLink'] == login['authUrl'] and 'vk-audio' not in login['metaAll'] and 'ilyhalight' not in login['metaAll'], 'VK meta must point to VK auth, not a third-party token service')
    # Empty token: friendly hint, no API call.
    pg.locator('.gate-setup-modal #prov-vk [data-action="connect-provider"]').click()
    pg.wait_for_timeout(350)
    check(any('Укажите ссылку после входа или токен VK' in t for t in s.toasts()) and len(mock['calls']) == 0, 'empty VK token must not call the API')
    s.clear_toasts()
    # Token link -> sync -> gate opens.
    s.ev("""() => { const i = document.querySelector('.gate-setup-modal #prov-vk [data-provider-field="token"]');
        i.value = 'https://oauth.vk.com/blank.html#access_token=vk1.a.mock-token&expires_in=0&user_id=777';
        i.dispatchEvent(new Event('input', { bubbles: true }));
        document.querySelector('.gate-setup-modal #prov-vk [data-action="connect-provider"]').click(); return 1; }""")
    pg.wait_for_function("() => NP.providers.state.vk.live && !document.querySelector('.gate-setup-modal #prov-vk .is-loading')", timeout=12000)
    pg.wait_for_timeout(900)
    post = s.ev("""() => { const p = NP.providers, st = p.state.vk, imp = st.imported || {}; return { connected: p.connectedIds(), gateHidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated,
        modal: !!document.querySelector('.gate-setup-modal'), tracks: (imp.tracks || []).map(t => t.title), playlists: (imp.playlists || []).map(x => [x.title, x.trackIds.length]),
        live: NP.liveTracks.length, all: NP.allTracks().length, token: (p.cfg.vk || {}).token, user: st.user && st.user.name }; }""")
    print('  connected:', json.dumps(post, ensure_ascii=False))
    check(post['connected'] == ['vk'] and post['gateHidden'] and not post['gated'], 'connecting VK must open the gate')
    check(not post['modal'], 'gate setup modal must close after successful connection')
    check(post['token'].startswith('vk1.') and len(post['tracks']) == 3 and post['playlists'] == [['Мой VK плейлист', 2]], 'VK sync must import tracks and playlists: %r' % (post,))
    check(post['all'] >= 3 and 'vk1.' in [c['token'][:4] for c in mock['calls']][0], 'catalog calls must use the parsed token')
    s.shot('vk-connected')

    # Home is now a music dashboard, player is unlocked.
    s.go('#/home', 650)
    home = s.ev("() => ({ tiles: [...document.querySelectorAll('#view .svc-tile-state.on')].length, actions: [...document.querySelectorAll('#view .hero-actions a, #view .hero-actions button')].map(a => a.innerText.trim()), sections: [...document.querySelectorAll('#view .section-head h2')].map(h => h.innerText) })")
    print('  home after connect:', json.dumps(home, ensure_ascii=False))
    check(home['tiles'] == 1 and any('Слушать музыку' in a for a in home['actions']), 'home must reflect connected service')

    # Library lists imported tracks; clicking a row plays real audio.
    s.go('#/library', 650)
    s.ev("() => { const b = document.querySelector('#view [data-action=\"lib-tab\"][data-tab=\"tracks\"]'); if (b) b.click(); return !!b; }")
    pg.wait_for_timeout(600)
    rows = s.ev("() => [...document.querySelectorAll('#view .track-row')].map(r => (r.querySelector('.tr-title') || {}).innerText || '')")
    print('  library rows:', rows)
    check(len(rows) >= 3 and any('Первый трек' in r for r in rows), 'library must list imported VK tracks')
    pg.locator('#view .track-row').first.click()
    pg.wait_for_timeout(600)
    st = s.ev("() => ({ cur: NP.player.current() && NP.player.current().title, playing: !!NP.player.state.playing, queue: NP.player.state.queue.length })")
    print('  playback:', json.dumps(st, ensure_ascii=False))
    check(st['playing'] and st['queue'] >= 3, 'clicking a row must start playback: %r' % (st,))
    if st['cur'] != 'Первый трек':
        # first row could be the playlist's first track; make sure real audio progress happens
        pass
    pg.wait_for_timeout(2400)
    st2 = s.ev("() => { const el = NP.audio.activeDeck().el; return { cur: NP.player.current() && NP.player.current().title, t: el.currentTime, dur: el.duration, paused: el.paused, rs: el.readyState, src: (el.currentSrc || '').split('/').pop() }; }")
    print('  audio:', json.dumps(st2, ensure_ascii=False))
    check(st2['t'] > 0.6 and not st2['paused'], 'audio must actually advance: %r' % (st2,))
    s.shot('vk-playing')

    # Locked track: a temporary stream URL is refreshed through audio.getById, playback continues.
    s.ev("() => { const r = [...document.querySelectorAll('#view .track-row')].find(x => /Закрытый трек/.test(x.innerText)); if (r) r.click(); return !!r; }")
    pg.wait_for_timeout(1600)
    locked = s.ev("() => ({ cur: NP.player.current() && NP.player.current().title, playing: !!NP.player.state.playing, src: (NP.audio.activeDeck().el.currentSrc || '').split('/').pop() })")
    print('  refreshed track:', json.dumps(locked, ensure_ascii=False))
    check(locked['cur'] == 'Закрытый трек' and locked['src'] == 'track1.wav', 'VK stream URL must refresh via audio.getById: %r' % (locked,))
    pg.locator('#view .track-row').first.click()
    pg.wait_for_timeout(500)

    # Search through the top search input (VK audio.search mock).
    s.go('#/search?q=найденный', 1100)
    found = s.ev("() => ({ rows: [...document.querySelectorAll('#view .track-row')].map(r => (r.querySelector('.tr-title') || {}).innerText || ''), dbg: { hash: location.hash, q: NP.ui.searchQuery, state: NP.ui.searchState && { q: NP.ui.searchState.q, loading: NP.ui.searchState.loading, remoteKeys: Object.keys(NP.ui.searchState.remote || {}), vk: ((NP.ui.searchState.remote || {}).vk || []).length }, body: ((document.querySelector('#search-body') || {}).innerText || '').slice(0, 220), vkConnected: NP.providers.state.vk.connected } })")
    print('  search rows:', found['rows'])
    print('  search dbg:', json.dumps(found['dbg'], ensure_ascii=False))
    print('  api calls:', [c['method'] for c in mock['calls']])
    check(any('Найденный трек' in r for r in found['rows']), 'search must return VK results: %r' % (found['rows'],))
    s.shot('vk-search')

    # Now playing overlay opens and closes (player is unlocked).
    s.ev("() => { NP.ui.openNowPlaying(); return 1; }")
    pg.wait_for_timeout(600)
    check(s.ev("() => document.querySelector('#nowplaying').classList.contains('open')"), 'now playing must open once a service is connected')
    s.shot('vk-nowplaying')
    pg.keyboard.press('Escape')
    pg.wait_for_timeout(500)

    # Disconnect the last service -> playback stops and the gate comes back.
    s.go('#/integrations', 650)
    pg.locator('#prov-vk [data-action="disconnect-provider"]').click()
    pg.wait_for_timeout(450)
    pg.locator('.modal-ok').click()
    pg.wait_for_timeout(900)
    after = s.ev("() => ({ gateHidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated, connected: NP.providers.connectedIds(), playing: !!NP.player.state.playing, queue: NP.player.state.queue.length, tracks: NP.allTracks().length, cards: document.querySelectorAll('#gate-list .gate-card').length, vkConnected: document.querySelector('#prov-vk').classList.contains('connected') })")
    print('  after disconnect:', json.dumps(after, ensure_ascii=False))
    check(not after['gateHidden'] and after['gated'] and after['connected'] == [], 'disconnecting last service must bring the gate back')
    check(not after['playing'] and after['queue'] == 0 and after['tracks'] == 0, 'gate must stop playback and clear queue')
    check(not after['vkConnected'] and after['cards'] == 4, 'provider card must be reset after disconnect')

    # Result of the built-in login window (exe) arrives as a novera:vk-login event.
    s.ev("() => { window.dispatchEvent(new CustomEvent('novera:vk-login', { detail: { ok: false, error: 'cancelled' } })); return 1; }")
    pg.wait_for_timeout(350)
    check(any('Вход через VK отменён' in t for t in s.toasts()) and s.ev("() => NP.providers.connectedIds().length") == 0, 'cancelled VK login must show an info toast and stay disconnected')
    s.clear_toasts()
    s.ev("() => { window.dispatchEvent(new CustomEvent('novera:vk-login', { detail: { ok: true, token: 'vk1.a.mock-token-2', userId: '777' } })); return 1; }")
    pg.wait_for_function("() => { const p = NP.providers; return !!(p.state.vk && p.state.vk.live) && (p.cfg.vk || {}).token === 'vk1.a.mock-token-2'; }", timeout=12000)
    pg.wait_for_timeout(550)
    evt = s.ev("""() => { const p = NP.providers; return { connected: p.connectedIds(), token: (p.cfg.vk || {}).token, gateHidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated,
        playing: !!NP.player.state.playing, tracks: ((p.state.vk.imported || {}).tracks || []).length,
        toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')) }; }""")
    print('  login event result:', json.dumps(evt, ensure_ascii=False))
    check(evt['connected'] == ['vk'] and evt['token'] == 'vk1.a.mock-token-2' and evt['gateHidden'] and not evt['gated'] and evt['tracks'] == 3, 'VK login event must save the token, sync and open the gate: %r' % (evt,))
    check(any('VK Музыка подключена' in t for t in evt['toasts']), 'VK login event must show the success toast: %r' % (evt['toasts'],))
    s.dump('vk')


def scenario_misc(s):
    """Palette, themes, modals and search route in a clean gated session."""
    print('== misc ==')
    pg = s.pg
    s.reset()
    check(s.ev("() => !document.querySelector('#gate').hidden"), 'reset session must start gated')

    # Command palette: no demo commands, navigation still works while gated.
    pg.keyboard.press('Control+k')
    pg.wait_for_timeout(600)
    pal = s.ev("() => ({ open: !!NP.ui._paletteOpen, items: [...document.querySelectorAll('#palette-root .palette-item')].map(i => i.innerText.replace(/\\n/g, ' | ').slice(0, 80)) })")
    print('  palette:', pal['open'], len(pal['items']))
    check(pal['open'] and len(pal['items']) >= 8, 'palette must open')
    bad = [x for x in pal['items'] if ('демо' in x.lower() or 'aurora' in x.lower()) and 'тема' not in x.lower()]
    check(not bad, 'palette must not contain demo commands: %r' % (bad,))
    s.ev("() => { const i = document.querySelector('#palette-input'); i.value = 'что нового'; i.dispatchEvent(new Event('input', { bubbles: true })); return 1; }")
    pg.wait_for_timeout(350)
    pg.keyboard.press('ArrowDown')
    pg.keyboard.press('Enter')
    pg.wait_for_timeout(650)
    check(s.ev("() => location.hash") == '#/versions', 'palette must navigate to «Что нового»')
    s.shot('misc-versions')

    # Blocked playback command from the palette must not play while gated.
    s.ev("() => { NP.ui.openPalette(); const i = document.querySelector('#palette-input'); i.value = 'смешать'; i.dispatchEvent(new Event('input', { bubbles: true })); return 1; }")
    pg.wait_for_timeout(400)
    pg.keyboard.press('Enter')
    pg.wait_for_timeout(400)
    check(not s.ev("() => !!NP.player.state.playing || NP.player.state.queue.length > 0"), 'palette playback command must be blocked while gated')

    # Themes: all 8 apply, light «minimal» stays light.
    themes = s.ev("() => NP.THEMES.map(t => t.id)")
    for tid in themes:
        s.ev("(id) => NP.player.setTheme(id)", tid)
        s.wait(120)
    light = s.ev("(id) => { NP.player.setTheme(id); return { attr: document.documentElement.dataset.theme }; }", 'minimal')
    s.wait(500)
    light.update(s.ev("() => { const cs = getComputedStyle(document.body); return { bg: cs.backgroundColor, fg: cs.color }; }"))
    print('  minimal:', light)
    check(light['attr'] == 'minimal', 'minimal theme must apply')
    s.go('#/versions', 500)
    s.shot('misc-minimal')
    s.ev("() => NP.player.setTheme('aurora')")
    s.wait(150)

    # Modals available while gated: settings, profile, shortcuts, theme studio, sleep.
    for name, fn in [('openSettings', 'openSettings'), ('openProfile', 'openProfile'), ('openShortcuts', 'openShortcuts'), ('openThemeStudio', 'openThemeStudio'), ('openSleep', 'openSleep')]:
        ok = s.ev("(fn) => { try { NP.ui[fn](); return document.querySelectorAll('#modal-root .modal').length; } catch (e) { return 'ERR ' + e; } }", fn)
        s.wait(250)
        s.ev("() => { NP.closeAllModals(); return 1; }")
        s.wait(350)
        print('  modal %-16s %s' % (name, ok))
        check(isinstance(ok, int) and ok >= 1, '%s must open while gated' % name)
    # Web version: no self-update button, settings explain that the web app updates on reload.
    s.ev("() => NP.ui.openSettings()")
    s.wait(450)
    webset = s.ev("""() => { const b = document.querySelector('#set-update'); const c = document.querySelector('#update-chip'); const a = b && b.querySelector('.js-upd-action'); const chk = b && b.querySelector('.js-upd-check');
        return b ? { supported: !!(NP.updater && NP.updater.supported), chipHidden: !c || c.hidden, status: (b.querySelector('.js-upd-status') || {}).innerText || '',
            note: (b.querySelector('.js-upd-note') || {}).innerText || '', checkHidden: !chk || chk.hidden || !chk.offsetParent, actionHidden: !a || a.hidden || !a.offsetParent } : null; }""")
    print('  web updater:', json.dumps(webset, ensure_ascii=False))
    check(webset and not webset['supported'] and webset['chipHidden'], 'web version must not show an update chip')
    check(webset and 'веб-версия' in webset['status'] and 'веб-версия обновляется сама' in webset['note'].lower() and webset['checkHidden'] and webset['actionHidden'],
          'web settings must explain that the web version updates on reload, without download/install buttons')
    s.ev("() => { NP.closeAllModals(); return 1; }")
    s.wait(350)
    s.go('#/home', 500)
    # Data actions not allowed by gate (new playlist) are blocked.
    s.ev("() => { const b = document.querySelector('[data-action=\"new-playlist\"]'); if (b) b.click(); return 1; }")
    s.wait(400)
    check(s.ev("() => document.querySelectorAll('#modal-root .modal').length") == 0, 'creating playlists must be blocked while gated')
    s.dump('misc')


def main():
    which = sys.argv[1:] or ['all']
    if 'all' in which:
        which = ['gate', 'vk', 'misc']
    with sync_playwright() as p:
        browser = p.chromium.launch(channel='chrome', headless=True, args=['--autoplay-policy=no-user-gesture-required', '--mute-audio'])
        ctx = browser.new_context(viewport={'width': 1440, 'height': 900}, device_scale_factor=1)
        pg = ctx.new_page()
        cdp = ctx.new_cdp_session(pg)
        s = Session(pg, cdp)
        failed = []
        try:
            s.boot('#/home')
            s.reset()
            s.clear_logs()
            fns = {'gate': scenario_gate, 'vk': scenario_vk, 'misc': scenario_misc}
            for w in which:
                if w not in fns:
                    continue
                if w == 'vk':
                    s.ev("() => { try { NP.providers.disconnect('vk'); } catch (e) {} return 1; }")
                    s.wait(400)
                try:
                    fns[w](s)
                except Exception as exc:
                    failed.append(w)
                    print('  !! scenario %s failed: %s' % (w, exc))
                    s.shot('fail-' + w)
                    s.dump(w + ' (after failure)')
        finally:
            browser.close()
    print('RESULT:', 'FAILED ' + ', '.join(failed) if failed else 'OK')
    sys.exit(1 if failed else 0)


if __name__ == '__main__':
    main()
