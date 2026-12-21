# -*- coding: utf-8 -*-
"""
Interactive UI test for Novera (local Chrome via Playwright + CDP screenshots).
Usage:  python tools/uitest.py [views] [playback] [drawers] [modals] [themes] [misc] [all]
Screenshots: %TEMP%/opencode/novera-shots/.
"""
import base64
import json
import os
import sys
import time
import urllib.parse

from playwright.sync_api import sync_playwright

URL = os.environ.get('NOVERA_URL', 'http://127.0.0.1:47317/')
SHOTS = os.path.join(os.environ.get('TEMP', '.'), 'opencode', 'novera-shots')
os.makedirs(SHOTS, exist_ok=True)


class Session:
    def __init__(self, pg, cdp, width=1440, height=900):
        self.pg = pg
        self.cdp = cdp
        self.errors = []
        self.warnings = []
        pg.on('console', self._on_console)
        pg.on('pageerror', lambda e: self.errors.append('PAGEERROR: ' + str(e)))
        pg.on('response', lambda r: self.warnings.append('HTTP %d: %s' % (r.status, r.url)) if r.status >= 400 else None)
        self.width, self.height = width, height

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
        self.pg.wait_for_timeout(1200)

    def go(self, hash_, wait=650):
        self.ev("(h) => { location.hash = h; return 1; }", hash_)
        self.pg.wait_for_timeout(wait)

    def shot(self, name):
        path = os.path.join(SHOTS, name + '.png')
        res = self.cdp.send('Page.captureScreenshot', {'format': 'png', 'captureBeyondViewport': False})
        with open(path, 'wb') as f:
            f.write(base64.b64decode(res['data']))
        return path

    def ev(self, js, arg=None):
        return self.pg.evaluate(js, arg) if arg is not None else self.pg.evaluate(js)

    def wait(self, ms):
        self.pg.wait_for_timeout(ms)

    def click_action(self, action, extra=''):
        """DOM click on a data-action element (no auto-scroll/visibility requirement)."""
        return self.ev("([a, x]) => { const el = document.querySelector('[data-action=\"' + a + '\"]' + (x || '')); if (!el) return 'MISSING ' + a; el.click(); return 'ok'; }", [action, extra])

    def dump(self, label):
        if self.errors or self.warnings:
            print('  [%s] errors=%s warnings=%s' % (label, json.dumps(self.errors, ensure_ascii=False), json.dumps(self.warnings[:6], ensure_ascii=False)))
        else:
            print('  [%s] clean' % label)
        self.clear_logs()


def scenario_views(s):
    print('== views ==')
    routes = [
        ('home', '#/home'),
        ('search-empty', '#/search'),
        ('search', '#/search?q=aurora'),
        ('library', '#/library'),
        ('liked', '#/liked'),
        ('local', '#/local'),
        ('recent', '#/recent'),
        ('playlist', '#/playlist/for-you'),
        ('album', '#/album/album-polar-light'),
        ('artist', '#/artist/Lumen%20Tide'),
        ('genre', '#/genre/Ambient'),
        ('integrations', '#/integrations'),
        ('notfound', '#/nope'),
    ]
    for name, h in routes:
        s.go(h, 550 if not h.startswith('#/search') else 900)
        info = s.ev("""() => { const v = document.querySelector('#view'); const r = v.getBoundingClientRect();
            return { cls: v.className, n: v.children.length, len: v.innerText.length, h: Math.round(v.scrollHeight), w: Math.round(r.width),
                     head: (v.querySelector('h1, .page-title, .page-hero h1') || {}).innerText || '', scrollW: v.scrollWidth, clientW: v.clientWidth,
                     side: !!document.querySelector('#sidebar .nav-item.active') }; }""")
        flag = ''
        if info['n'] < 1 or info['len'] < 20:
            flag = '  <-- EMPTY?'
        if info['scrollW'] > info['clientW'] + 2:
            flag += '  <-- H-OVERFLOW %d>%d' % (info['scrollW'], info['clientW'])
        print('  %-14s %-26s children=%d h=%d head=%r%s' % (name, info['cls'], info['n'], info['h'], info['head'][:40], flag))
        if name in ('search', 'library', 'album', 'artist', 'integrations', 'playlist', 'liked', 'genre', 'search-empty', 'recent', 'local', 'notfound'):
            s.shot('view-' + name)
    s.dump('views')


def scenario_playback(s):
    print('== playback ==')
    s.ev("""() => { const list = NP.TRACKS.slice(); NP.player.playContext(list, 1, { type: 'demo', id: 'all', name: 'Все треки Novera' }); return list[1].id; }""")
    s.wait(500)
    s.go('#/home', 300)
    s.wait(2600)
    st = s.ev("""() => { const a = NP.audio; const d = a.activeDeck(); const el = d.el;
        return { title: NP.player.current() && NP.player.current().title, playing: NP.player.state.playing, t: el.currentTime, dur: el.duration, src: el.currentSrc.split('/').slice(-1)[0],
                 rs: el.readyState, paused: el.paused, buffered: el.buffered.length ? el.buffered.end(0) : 0, appCls: document.querySelector('#app').className,
                 pbTitle: document.querySelector('#pb-title').innerText, pbCur: document.querySelector('#pb-time-cur').innerText, pbDur: document.querySelector('#pb-time-dur').innerText,
                 ctxState: a.ctx && a.ctx.state }; }""")
    print('  started:', json.dumps(st, ensure_ascii=False))
    assert st['playing'], 'expected playing state'
    assert st['t'] > 0.8, 'audio time did not advance: %r' % st['t']
    assert st['rs'] >= 2, 'audio not loaded: readyState=%r' % st['rs']
    s.shot('playback-home')
    # real user click on play/pause button in the player bar
    s.pg.click('#pb-play')
    s.wait(500)
    paused = s.ev("() => ({ playing: NP.player.state.playing, paused: NP.audio.activeDeck().el.paused, t: NP.audio.activeDeck().el.currentTime })")
    print('  after pause click:', paused)
    assert paused['paused'] and not paused['playing'], 'pause click did not pause'
    s.pg.click('#pb-play')
    s.wait(900)
    playing = s.ev("() => ({ playing: NP.player.state.playing, paused: NP.audio.activeDeck().el.paused, t: NP.audio.activeDeck().el.currentTime })")
    print('  after play click:', playing)
    assert playing['playing'] and not playing['paused'] and playing['t'] > paused['t'], 'play click did not resume'
    # seek via engine API and check element + slider progress
    s.ev("() => { NP.player.seek(45); return 1; }")
    s.wait(1400)
    sk = s.ev("""() => { const el = NP.audio.activeDeck().el; return { t: el.currentTime, paused: el.paused, cur: document.querySelector('#pb-time-cur').innerText, fill: document.querySelector('#pb-progress').style.getPropertyValue('--p') }; }""")
    print('  after seek(45):', sk)
    assert abs(sk['t'] - 45) < 4, 'seek did not apply: %r' % sk['t']
    assert not sk['paused'], 'seek paused playback'
    # next / prev via UI buttons
    s.pg.click('#pb-next')
    s.wait(1500)
    nxt = s.ev("() => ({ title: NP.player.current().title, playing: NP.player.state.playing, t: NP.audio.activeDeck().el.currentTime })")
    print('  after next:', nxt)
    assert nxt['title'] != st['title'], 'next did not change track'
    s.pg.click('#pb-prev')
    s.wait(700)
    # like toggle via UI
    before = s.ev("() => NP.player.state.liked.slice()")
    s.pg.click('#pb-like')
    s.wait(300)
    after = s.ev("() => NP.player.state.liked.slice()")
    print('  like toggled:', before != after)
    # volume via slider? change through API and check
    s.ev("() => { NP.player.setVolume(0.5); return 1; }")
    s.wait(200)
    print('  volume:', s.ev("() => ({ st: NP.player.state.volume, deck: +NP.audio.activeDeck().el.volume.toFixed(2) })"))
    s.dump('playback')


def scenario_drawers(s):
    print('== drawers ==')
    s.go('#/home', 300)
    # queue tab
    s.click_action('toggle-queue')
    s.wait(450)
    if s.ev("() => document.querySelector('#app').classList.contains('drawer-closed')"):
        s.click_action('toggle-queue')
        s.wait(450)
    print('  drawer after toggle-queue:', s.ev("() => ({ tab: NP.ui.drawerTab, closed: document.querySelector('#app').classList.contains('drawer-closed'), items: document.querySelectorAll('#drawer-queue .q-item').length })"))
    s.shot('drawer-queue')
    # lyrics tab via topbar button
    if s.ev("() => !!document.querySelector('[data-action=\"toggle-lyrics\"]')"):
        s.click_action('toggle-lyrics')
    s.wait(700)
    print('  lyrics:', s.ev("() => ({ tab: NP.ui.drawerTab, lines: document.querySelectorAll('#drawer-lyrics .lyr-line').length, head: (document.querySelector('#drawer-lyrics') || {}).innerText.slice(0, 60) })"))
    s.shot('drawer-lyrics')
    # sound tab
    if s.ev("() => !!document.querySelector('[data-action=\"toggle-drawer\"][data-drawer-tab=\"sound\"]')"):
        s.click_action('toggle-drawer', '[data-drawer-tab="sound"]')
    else:
        s.ev("() => { NP.ui.setDrawerTab('sound'); return 1; }")
    s.wait(500)
    print('  sound:', s.ev("() => ({ tab: NP.ui.drawerTab, bands: document.querySelectorAll('#drawer-sound .eq-band').length, presets: document.querySelectorAll('#drawer-sound [data-action=\"eq-preset\"]').length, ready: document.querySelector('#drawer-sound').dataset.ready || '' })"))
    s.shot('drawer-sound')
    # choose preset 'bass' if exists (or second preset)
    s.ev("() => { const p = document.querySelectorAll('#drawer-sound [data-action=\"eq-preset\"]'); if (p[1]) p[1].click(); return 1; }")
    s.wait(400)
    print('  eq after preset click:', s.ev("() => NP.player.state.eq.slice()"))
    s.dump('drawers')


def scenario_modals(s):
    print('== modals ==')
    s.go('#/home', 400)
    mods = [
        ('theme-studio', "() => NP.ui.openThemeStudio()"),
        ('settings', "() => NP.ui.openSettings()"),
        ('shortcuts', "() => NP.ui.openShortcuts()"),
        ('sleep', "() => NP.ui.openSleep()"),
        ('profile', "() => NP.ui.openProfile()"),
    ]
    for name, opener in mods:
        s.ev("(code) => { (new Function('return (' + code + ')()'))(); return 1; }", opener)
        s.wait(700)
        info = s.ev("""() => { const m = document.querySelector('#modal-root .modal'); if (!m) return null; const b = m.querySelector('.modal-body'); return { title: (m.querySelector('.modal-heading') || {}).innerText || '', h: m.getBoundingClientRect().height, w: m.getBoundingClientRect().width, bodyScroll: b ? b.scrollHeight : 0, bodyClient: b ? b.clientHeight : 0, overflowX: b ? b.scrollWidth - b.clientWidth : 0 }; }""")
        print('  %-13s %s' % (name, json.dumps(info, ensure_ascii=False)))
        s.shot('modal-' + name)
        if name == 'settings':
            # toggle a switch inside settings to check it does not crash
            s.ev("() => { const sw = document.querySelector('#modal-root [data-action=\"toggle-bg-anim\"]'); if (sw) sw.click(); return !!sw; }")
            s.wait(300)
            s.ev("() => { const sw = document.querySelector('#modal-root [data-action=\"toggle-bg-anim\"]'); if (sw) sw.click(); return !!sw; }")
            s.wait(200)
        s.pg.keyboard.press('Escape')
        s.wait(450)
        left = s.ev("() => document.querySelectorAll('#modal-root .modal').length")
        if left:
            print('   ! modal did not close on Escape:', name)
            s.ev("() => NP.ui.closeModal && NP.ui.closeModal(); return 1;")
            s.wait(300)
    # playlist form
    s.ev("() => { NP.ui.openPlaylistForm('new'); return 1; }")
    s.wait(600)
    s.shot('modal-playlist-form')
    print('  playlist form inputs:', s.ev("() => document.querySelectorAll('#modal-root input, #modal-root textarea').length"))
    s.pg.keyboard.press('Escape'); s.wait(350)
    # add-to-playlist picker
    s.ev("() => { NP.ui.openAddToPlaylist('neon-highway'); return 1; }")
    s.wait(600)
    s.shot('modal-pick')
    print('  picker:', s.ev("() => ({ items: document.querySelectorAll('#modal-root .pick-item').length, text: (document.querySelector('#modal-root .pick') || {}).innerText.slice(0, 80) })"))
    s.pg.keyboard.press('Escape'); s.wait(350)
    # track context menu
    s.ev("() => { const b = document.querySelector('#view .track-row [data-action=\"track-menu\"]'); if (b) b.click(); return !!b; }")
    s.wait(500)
    print('  ctx menu:', s.ev("() => { const m = document.querySelector('#menu-root .ctx-menu'); if (!m) return null; const r = m.getBoundingClientRect(); return { cls: m.className, items: m.querySelectorAll('.ctx-item').length, x: Math.round(r.left), y: Math.round(r.top), r: Math.round(r.right), b: Math.round(r.bottom), vw: innerWidth, vh: innerHeight }; }"))
    s.shot('ctx-menu')
    s.pg.keyboard.press('Escape'); s.wait(350)
    # command palette
    s.pg.keyboard.press('Control+k')
    s.wait(600)
    print('  palette:', s.ev("() => { const p = document.querySelector('#palette-root .palette'); if (!p) return null; const r = p.getBoundingClientRect(); return { open: NP.ui._paletteOpen, items: p.querySelectorAll('.palette-item').length, groups: [...p.querySelectorAll('.palette-group')].map(g => g.innerText), h: Math.round(r.height) }; }"))
    s.shot('palette')
    s.pg.keyboard.type('neon', delay=40)
    s.wait(400)
    print('  palette after typing:', s.ev("() => [...document.querySelectorAll('#palette-root .palette-item')].map(i => i.innerText.replace(/\\n/g, ' | ').slice(0, 60))"))
    s.shot('palette-query')
    s.pg.keyboard.press('Escape'); s.wait(350)
    s.dump('modals')


def scenario_themes(s):
    print('== themes ==')
    s.go('#/integrations', 400)
    ids = s.ev("() => NP.THEMES.map(t => t.id)")
    print('  themes:', ids)
    for tid in ids:
        s.ev("(t) => { NP.player.setTheme(t); return 1; }", tid)
        s.wait(450)
        got = s.ev("() => ({ attr: document.documentElement.dataset.theme, pill: document.querySelector('#theme-pill-name').innerText, bg: getComputedStyle(document.body).backgroundColor, srcChip: (() => { const c = document.querySelector('.src-chip'); return c ? getComputedStyle(c).color : ''; })() })")
        print('  %-8s -> %s' % (tid, json.dumps(got, ensure_ascii=False)))
        if tid in ('vinyl', 'neon', 'minimal', 'sakura'):
            s.shot('theme-' + tid)
    s.ev("() => { NP.player.setTheme('aurora'); return 1; }")
    s.wait(300)
    # light theme contrast check on home
    s.ev("() => { NP.player.setTheme('minimal'); location.hash = '#/home'; return 1; }")
    s.wait(700)
    s.shot('theme-minimal-home')
    s.ev("() => { NP.player.setTheme('aurora'); return 1; }")
    s.dump('themes')


def scenario_misc(s):
    print('== misc ==')
    s.go('#/home', 500)
    # now playing overlay
    s.ev("() => { NP.ui.openNowPlaying(); return 1; }")
    s.wait(900)
    print('  nowplaying:', s.ev("() => { const n = document.querySelector('#nowplaying'); const r = n.getBoundingClientRect(); return { open: n.classList.contains('open'), cls: n.className, w: Math.round(r.width), h: Math.round(r.height), title: document.querySelector('#np-title').innerText }; }"))
    s.shot('nowplaying')
    s.click_action('close-nowplaying')
    s.wait(400)
    # search flow with real typing
    s.go('#/search', 500)
    s.pg.fill('#search-input', 'neon')
    s.wait(1600)
    print('  search neon:', s.ev("() => ({ rows: document.querySelectorAll('#search-body .track-row').length, bodyLen: document.querySelector('#search-body').innerText.length, cards: document.querySelectorAll('#search-body .card').length, text: document.querySelector('#search-body').innerText.slice(0, 90).replace(/\\n+/g, ' / ') })"))
    s.shot('search-results')
    s.pg.fill('#search-input', 'zzzzqqq')
    s.wait(1500)
    print('  search empty:', s.ev("() => ({ rows: document.querySelectorAll('#search-body .track-row').length, text: document.querySelector('#search-body').innerText.slice(0, 120).replace(/\\n+/g, ' / ') })"))
    s.shot('search-empty-result')
    # narrow viewport
    s.pg.set_viewport_size({'width': 1120, 'height': 720})
    s.go('#/home', 700)
    s.wait(500)
    layout = s.ev("""() => { const r = (sel) => { const e = document.querySelector(sel); if (!e) return null; const b = e.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.top), Math.round(b.width), Math.round(b.height)]; };
        return { app: document.querySelector('#app').className, sidebar: r('#sidebar'), view: r('#view'), drawer: r('#drawer'), player: r('#playerbar'), docW: document.documentElement.scrollWidth, winW: innerWidth, heroH: (document.querySelector('.hero') || {}).offsetHeight }; }""")
    print('  narrow 1120x720:', json.dumps(layout, ensure_ascii=False))
    s.shot('narrow-home')
    # mobile-ish
    s.pg.set_viewport_size({'width': 860, 'height': 720})
    s.wait(600)
    s.shot('narrow-860')
    print('  860:', s.ev("() => ({ cls: document.querySelector('#app').className, docW: document.documentElement.scrollWidth, winW: innerWidth })"))
    s.pg.set_viewport_size({'width': 1440, 'height': 900})
    s.wait(400)
    s.dump('misc')


def scenario_flows(s):
    print('== flows ==')
    s.go('#/home', 400)
    # 1) palette: type query, press Enter on "search catalog" -> lands on search page with query
    s.pg.keyboard.press('Control+k'); s.wait(450)
    s.pg.keyboard.type('sakura', delay=30); s.wait(350)
    first = s.ev("() => { const el = document.querySelector('#palette-root .palette-item.sel, #palette-root .palette-item'); return el ? el.innerText.replace(/\\n/g, ' | ') : null; }")
    print('  palette first item:', first)
    s.pg.keyboard.press('Enter'); s.wait(900)
    st = s.ev("() => ({ hash: location.hash, q: NP.ui.searchQuery, top: document.querySelector('#top-search-input').value, input: (document.querySelector('#search-input') || {}).value, rows: document.querySelectorAll('#search-body .track-row').length, paletteOpen: !!NP.ui._paletteOpen })")
    print('  after palette Enter:', st)
    assert st['rows'] >= 1, 'palette search did not return rows'
    # 2) deep link #/search?q=rain
    s.go('#/search?q=rain', 900)
    dl = s.ev("() => ({ hash: location.hash, q: NP.ui.searchQuery, input: (document.querySelector('#search-input') || {}).value, rows: document.querySelectorAll('#search-body .track-row').length, titles: [...document.querySelectorAll('#search-body .tr-title')].map(e => e.innerText) })")
    print('  deep link search?q=rain:', dl)
    # 3) create user playlist via form
    s.ev("() => { NP.ui.openPlaylistForm('new'); return 1; }")
    s.wait(500)
    s.pg.fill('#pl-form-title', 'Тестовый вайб')
    s.pg.fill('#pl-form-desc', 'Проверка создания плейлиста')
    s.pg.click('#modal-root .modal-ok')
    s.wait(900)
    pl = s.ev("() => ({ hash: location.hash, pls: NP.player.state.userPlaylists.map(p => p.title + ':' + (p.trackIds || []).length), side: [...document.querySelectorAll('#side-playlists .side-item, #side-playlists a')].map(e => e.innerText.replace(/\\n/g, ' ').slice(0, 30)).slice(0, 12), viewHead: (document.querySelector('#view h1') || {}).innerText || '' })")
    print('  after create playlist:', json.dumps(pl, ensure_ascii=False))
    assert pl['pls'] and pl['pls'][0].startswith('Тестовый вайб'), 'playlist was not created'
    userPlId = s.ev("() => NP.player.state.userPlaylists[0].id")
    # 4) add track via picker
    s.ev("() => { NP.ui.openAddToPlaylist('neon-highway'); return 1; }")
    s.wait(550)
    picks = s.ev("() => [...document.querySelectorAll('#modal-root .pick-item')].map(e => ({ txt: e.innerText.replace(/\\n/g, ' | ').slice(0, 40), has: e.classList.contains('has') }))")
    print('  picker items:', picks)
    s.ev("(id) => { const el = document.querySelector('#modal-root .pick-item[data-id=\"' + id + '\"]') || [...document.querySelectorAll('#modal-root .pick-item')].find(e => e.innerText.includes('Тестовый вайб')); if (el) el.click(); return !!el; }", userPlId)
    s.wait(500)
    added = s.ev("() => ({ ids: NP.player.state.userPlaylists[0].trackIds.slice(), hasCls: (document.querySelector('#modal-root .pick-item') || {}).className })")
    print('  after pick click:', added)
    s.pg.keyboard.press('Escape'); s.wait(350)
    s.go('#/playlist/' + userPlId, 600) if False else s.ev("(id) => { location.hash = '#/playlist/' + id; return 1; }", userPlId)
    s.wait(700)
    pv = s.ev("() => ({ head: (document.querySelector('#view h1') || {}).innerText || '', rows: document.querySelectorAll('#view .track-row').length, text: document.querySelector('#view').innerText.slice(0, 160).replace(/\\n+/g, ' / ') })")
    print('  playlist view:', json.dumps(pv, ensure_ascii=False))
    s.shot('flow-playlist')
    # 5) import a local file through the real file input
    s.go('#/local', 400)
    s.pg.set_input_files('#file-input', os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'assets', 'audio', 'glass-garden.mp3'))
    s.wait(2500)
    loc = s.ev("() => ({ local: (NP.localTracks || []).map(t => t.title + ' [' + Math.round(t.duration) + 's]'), rows: document.querySelectorAll('#view .track-row').length, playing: NP.player.state.playing, cur: NP.player.current() && NP.player.current().title, t: NP.audio.activeDeck().el.currentTime, src: (NP.audio.activeDeck().el.currentSrc || '').slice(0, 12) })")
    print('  after import:', json.dumps(loc, ensure_ascii=False))
    s.shot('flow-local')
    assert len(loc['local']) == 1, 'local file not imported'
    s.wait(1200)
    t2 = s.ev("() => ({ t: NP.audio.activeDeck().el.currentTime, playing: NP.player.state.playing, dur: NP.audio.activeDeck().el.duration })")
    print('  local playback:', t2)
    # 6) persistence after reload: theme + playlist + local file
    s.ev("() => { NP.player.setTheme('vinyl'); NP.player.setVolume(0.66); return 1; }")
    s.wait(400)
    s.pg.reload()
    s.pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(1500)
    st2 = s.ev("() => ({ hash: location.hash, theme: document.documentElement.dataset.theme, pls: NP.player.state.userPlaylists.map(p => p.title + ':' + p.trackIds.length), local: (NP.localTracks || []).map(t => t.title + ' ' + Math.round(t.duration) + 's'), vol: NP.player.state.volume, liked: NP.player.state.liked.length, hist: NP.player.state.history.length })")
    print('  after reload:', json.dumps(st2, ensure_ascii=False))
    assert st2['theme'] == 'vinyl', 'theme did not persist'
    assert st2['pls'] and st2['pls'][0] == 'Тестовый вайб:1', 'playlist did not persist'
    assert len(st2['local']) == 1, 'local file did not persist'
    # reset theme for following tests
    s.ev("() => { NP.player.setTheme('aurora'); return 1; }")
    # 7) provider card: empty connect shows toast, invalid token sync fails gracefully
    s.go('#/integrations', 450)
    s.ev("() => { const b = document.querySelector('#view .prov-card [data-action=\"connect-provider\"]'); if (b) b.click(); return !!b; }")
    s.wait(500)
    print('  provider empty connect toasts:', s.ev("() => [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 70))"))
    s.shot('flow-integrations-toast')
    s.dump('flows')


def scenario_oauth(s):
    """Yandex Music OAuth (PKCE) flow with intercepted oauth.yandex.ru / api.music.yandex.net."""
    print('== oauth ==')
    pg = s.pg
    mock = {'refresh_ok': True, 'token_calls': [], 'api_calls': []}

    def json_route(route, payload, status=200):
        route.fulfill(status=status, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'application/json; charset=utf-8'},
                      body=json.dumps(payload, ensure_ascii=False))

    def on_token(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'content-type', 'Access-Control-Allow-Methods': 'POST, OPTIONS'})
            return
        body = req.post_data or ''
        mock['token_calls'].append({'method': req.method, 'body': body})
        params = urllib.parse.parse_qs(body)
        if params.get('grant_type') == ['refresh_token']:
            if not mock['refresh_ok']:
                json_route(route, {'error': 'invalid_grant', 'error_description': 'Token revoked'}, status=400)
            else:
                json_route(route, {'access_token': 'ya-access-refreshed', 'refresh_token': 'ya-refresh-2', 'expires_in': 31536000, 'token_type': 'bearer'})
            return
        json_route(route, {'access_token': 'ya-access-token', 'refresh_token': 'ya-refresh-token', 'expires_in': 31536000, 'token_type': 'bearer'})

    def on_api(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'authorization, accept-language', 'Access-Control-Allow-Methods': 'GET, OPTIONS'})
            return
        mock['api_calls'].append({'method': req.method, 'url': req.url, 'auth': (req.headers or {}).get('authorization', '')})
        path = urllib.parse.urlparse(req.url).path
        if path == '/account/status':
            json_route(route, {'result': {'account': {'uid': 12345, 'login': 'novera-tester', 'displayName': 'Тестер Яндекс', 'avatarUrl': ''}}})
        elif path == '/users/12345/playlists/list':
            json_route(route, {'result': [{'kind': 3, 'title': 'Мой плейлист', 'description': 'Из теста'}]})
        elif path == '/users/12345/playlists/3':
            json_route(route, {'result': {'tracks': [{'track': {'id': 555, 'title': 'Тестовый трек', 'artists': [{'name': 'Артист Тест'}], 'albums': [{'id': 77, 'title': 'Альбом Тест'}], 'durationMs': 200000}}]}})
        else:
            json_route(route, {'error': 'unexpected path', 'path': path}, status=400)

    def on_authorize(route):
        mock['authorize_url'] = route.request.url
        route.fulfill(status=200, content_type='text/html; charset=utf-8', body='<!doctype html><html><body><h1 id="stub">Yandex OAuth stub</h1></body></html>')

    pg.route('https://oauth.yandex.ru/token', on_token)
    pg.route('https://oauth.yandex.ru/authorize**', on_authorize)
    pg.route('https://api.music.yandex.net/**', on_api)

    # 1) Yandex card UI
    YANDEX_DEFAULT_ID = '194391ed8f5644169fa04d21e50e4a29'
    s.go('#/integrations', 650)
    info = s.ev("""() => {
      const c = document.querySelector('#prov-yandex');
      if (!c) return null;
      const rc = c.querySelector('.field.readonly code');
      return {
        status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(),
        loginBtn: !!c.querySelector('[data-action="yandex-login"]'),
        clientInput: !!c.querySelector('[data-provider-field="clientId"]'),
        clientValue: (c.querySelector('[data-provider-field="clientId"]') || {}).value || '',
        hint: ((c.querySelector('.oauth-head small') || {}).innerText || '').trim(),
        defaultId: NP.providers.yandexClientId(),
        redirect: rc ? rc.textContent : '',
        details: !!c.querySelector('details.prov-advanced'),
        tokenFallback: !!c.querySelector('[data-action="connect-yandex-token"]'),
        tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim(),
        loginColor: getComputedStyle(c.querySelector('[data-action="yandex-login"]')).backgroundColor,
      };
    }""")
    print('  yandex card:', json.dumps(info, ensure_ascii=False))
    assert info and info['loginBtn'] and info['clientInput'] and info['details'] and info['tokenFallback'], 'yandex OAuth UI missing'
    assert info['redirect'] == URL, 'redirect uri mismatch: %r vs %r' % (info['redirect'], URL)
    assert 'PKCE' in info['tag'], 'tag should mention PKCE'
    assert info['clientValue'] == YANDEX_DEFAULT_ID and info['defaultId'] == YANDEX_DEFAULT_ID, 'embedded Yandex Client ID not prefilled: %r / %r' % (info['clientValue'], info['defaultId'])
    assert 'встроенный' in info['hint'].lower(), 'embedded Client ID hint missing: %r' % info['hint']
    s.ev("() => { document.querySelector('#prov-yandex').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(350)
    s.shot('oauth-yandex-card')

    # 2) no Client ID at all (embedded default temporarily disabled) -> toast + focus
    s.ev("""() => { const c = document.querySelector('#prov-yandex'); const P = NP.providers; P._origYandexClientId = P.yandexClientId; P.yandexClientId = () => ''; c.querySelector('[data-provider-field="clientId"]').value = ''; c.querySelector('[data-action="yandex-login"]').click(); return 1; }""")
    s.wait(400)
    r = s.ev("() => ({ toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ')), focus: (document.activeElement && document.activeElement.getAttribute('data-provider-field')) || '', hash: location.hash })")
    print('  empty clientId:', r['toasts'], '| focus =', r['focus'])
    assert any('Client ID' in t for t in r['toasts']), 'no Client ID toast'
    assert r['focus'] == 'clientId' and r['hash'] == '#/integrations', 'clientId not focused / navigated away'
    s.ev("() => { const P = NP.providers; if (P._origYandexClientId) { P.yandexClientId = P._origYandexClientId; delete P._origYandexClientId; } return 1; }")

    # 2b) empty field + embedded default -> login proceeds with the embedded Client ID (no typing needed)
    pg.evaluate("""() => { const c = document.querySelector('#prov-yandex'); c.querySelector('[data-provider-field="clientId"]').value = ''; c.querySelector('[data-action="yandex-login"]').click(); return 1; }""")
    pg.wait_for_url('https://oauth.yandex.ru/authorize**', timeout=8000)
    au0 = urllib.parse.urlparse(mock.get('authorize_url') or pg.url)
    aq0 = urllib.parse.parse_qs(au0.query)
    pg.goto(URL + '#/integrations')
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    pkce0 = s.ev("() => JSON.parse(localStorage.getItem('novera.yandex.pkce') || 'null')")
    print('  embedded default authorize:', {k: aq0.get(k, [''])[0][:70] for k in ['response_type', 'client_id', 'redirect_uri', 'code_challenge_method']})
    assert aq0.get('client_id') == [YANDEX_DEFAULT_ID] and aq0.get('response_type') == ['code'] and aq0.get('redirect_uri') == [URL], 'embedded Client ID not used in authorize URL: %r' % aq0
    assert pkce0 and pkce0.get('clientId') == YANDEX_DEFAULT_ID and aq0.get('code_challenge_method') == ['S256'], 'embedded Client ID not stored in PKCE state'
    assert 'client_secret' not in au0.query, 'client_secret must not be sent'
    s.ev("() => { localStorage.removeItem('novera.yandex.pkce'); localStorage.removeItem('novera.provider.yandex'); return 1; }")
    s.wait(200)

    # 3) start PKCE login: fill Client ID, click, land on Yandex stub
    pg.evaluate("""() => { const c = document.querySelector('#prov-yandex'); const i = c.querySelector('[data-provider-field="clientId"]'); i.value = 'novera-test-client'; c.querySelector('[data-action="yandex-login"]').click(); return 1; }""")
    pg.wait_for_url('https://oauth.yandex.ru/authorize**', timeout=8000)
    au = urllib.parse.urlparse(mock.get('authorize_url') or pg.url)
    aq = urllib.parse.parse_qs(au.query)
    # вернуться на origin приложения (без code/error), чтобы прочитать сохранённые PKCE и cfg
    pg.goto(URL + '#/integrations')
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    pkce = s.ev("() => JSON.parse(localStorage.getItem('novera.yandex.pkce') || 'null')")
    saved_cfg = s.ev("() => JSON.parse(localStorage.getItem('novera.provider.yandex') || '{}')")
    print('  authorize:', {k: aq.get(k, [''])[0][:70] for k in ['response_type', 'client_id', 'redirect_uri', 'state', 'code_challenge_method']}, '| challenge len', len((aq.get('code_challenge') or [''])[0]))
    assert aq.get('response_type') == ['code'] and aq.get('client_id') == ['novera-test-client'], 'bad authorize params: %r' % aq
    assert aq.get('redirect_uri') == [URL], 'bad redirect_uri: %r' % aq.get('redirect_uri')
    assert aq.get('code_challenge_method') == ['S256'] and len(aq['code_challenge'][0]) == 43, 'bad PKCE challenge'
    assert 'scope' not in aq, 'unexpected scope param'
    assert pkce and pkce.get('state') == aq['state'][0] and pkce.get('clientId') == 'novera-test-client' and len(pkce.get('verifier') or '') >= 43, 'pkce state not stored'
    assert saved_cfg.get('clientId') == 'novera-test-client', 'clientId not saved before redirect'
    assert 'client_secret' not in au.query and 'token' not in saved_cfg, 'secret/token must not be present at login start'
    expected_challenge = s.ev("""async (v) => { const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(v)); let s = ''; new Uint8Array(d).forEach(b => { s += String.fromCharCode(b); }); return btoa(s).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, ''); }""", pkce['verifier'])
    assert expected_challenge == aq['code_challenge'][0], 'S256(verifier) != code_challenge'
    print('  PKCE verified: S256(verifier) == code_challenge, state saved')

    # 4) simulate Yandex redirect back with code + state
    cb_url = URL + '?code=test-auth-code-1&state=' + urllib.parse.quote(pkce['state']) + '#/integrations'
    pg.goto(cb_url)
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(1800)
    post = s.ev("""() => {
      const p = NP.providers, cfg = p.cfg.yandex || {}, st = p.state.yandex || {}, imp = st.imported || {};
      const c = document.querySelector('#prov-yandex');
      return {
        search: location.search, hash: location.hash,
        connected: !!st.connected, live: !!st.live, error: st.error || null,
        user: st.user && (st.user.name || st.user.login), accrued: st.user && st.user.id,
        token: cfg.token || null, refresh: cfg.refreshToken || null, clientId: cfg.clientId || null, oauth: !!cfg.oauth,
        expiresDays: cfg.expiresAt ? Math.round((cfg.expiresAt - Date.now()) / 86400000) : 0,
        pkceLeft: localStorage.getItem('novera.yandex.pkce'),
        tracks: (imp.tracks || []).map(t => t.title + ' — ' + t.artist + ' [' + t.provider + ':' + t.providerId + ']'),
        playlists: (imp.playlists || []).map(pl => pl.title + ':' + pl.trackIds.length),
        liveTracks: NP.liveTracks.filter(t => t.provider === 'yandex').map(t => t.title),
        cardConnected: !!(c && c.classList.contains('connected')),
        cardBtn: c ? ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim() : '',
        cardStatus: c ? ((c.querySelector('.prov-status') || {}).innerText || '').trim() : '',
        toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 90)),
      };
    }""")
    print('  after callback:', json.dumps({k: post[k] for k in post if k != 'toasts'}, ensure_ascii=False))
    print('  toasts:', post['toasts'])
    assert post['search'] == '' and post['hash'] == '#/integrations', 'callback URL not cleaned: %r %r' % (post['search'], post['hash'])
    assert post['connected'] and post['live'] and post['error'] is None, 'yandex not connected/live'
    assert post['user'] == 'Тестер Яндекс' and post['accrued'] == 12345, 'account not loaded: %r' % post.get('user')
    assert post['token'] == 'ya-access-token' and post['refresh'] == 'ya-refresh-token' and post['clientId'] == 'novera-test-client' and post['oauth'], 'tokens not saved properly'
    assert post['expiresDays'] >= 300, 'expiry not saved'
    assert post['pkceLeft'] is None, 'pkce state not cleaned after exchange'
    assert post['tracks'] and 'Тестовый трек' in post['tracks'][0] and 'yandex:555' in post['tracks'][0] and 'Артист Тест' in post['tracks'][0], 'tracks not imported: %r' % post['tracks']
    assert post['playlists'] == ['Мой плейлист:1'], 'playlists not imported: %r' % post['playlists']
    assert post['liveTracks'] == ['Тестовый трек'], 'liveTracks not updated'
    assert post['cardConnected'] and 'Синхронизировать' in post['cardBtn'] and 'Тестер Яндекс' in post['cardStatus'], 'card did not re-render connected: %r / %r' % (post['cardBtn'], post['cardStatus'])
    assert any('Яндекс Музыка подключена' in t for t in post['toasts']), 'success toast missing'
    tok = [c for c in mock['token_calls'] if 'grant_type=authorization_code' in c['body']]
    assert len(tok) == 1, 'expected 1 token exchange, got %d' % len(tok)
    tp = urllib.parse.parse_qs(tok[0]['body'])
    print('  token exchange:', {k: (tp.get(k) or [''])[0][:70] for k in ['grant_type', 'code', 'client_id', 'code_verifier', 'client_secret']})
    assert tp.get('grant_type') == ['authorization_code'] and tp.get('code') == ['test-auth-code-1'], 'bad token request: %r' % tp
    assert tp.get('client_id') == ['novera-test-client'] and tp.get('code_verifier') == [pkce['verifier']], 'client_id / code_verifier mismatch'
    assert 'client_secret' not in tp, 'client_secret must not be sent'
    paths = [urllib.parse.urlparse(c['url']).path for c in mock['api_calls']]
    print('  api calls:', paths, '| auth:', sorted(set(c['auth'] for c in mock['api_calls'])))
    assert paths == ['/account/status', '/users/12345/playlists/list', '/users/12345/playlists/3'], 'unexpected API sequence: %r' % paths
    assert all(c['auth'] == 'OAuth ya-access-token' for c in mock['api_calls']), 'Authorization header wrong'
    s.ev("() => { document.querySelector('#prov-yandex').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(350)
    s.shot('oauth-yandex-connected')

    # 5) token refresh (expired -> refresh_token, no client_secret)
    n_api = len(mock['api_calls'])
    r1 = s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() - 5000 }); await P.syncYandex(); const cfg = P.cfg.yandex; return { token: cfg.token, refresh: cfg.refreshToken, days: Math.round((cfg.expiresAt - Date.now()) / 86400000), connected: P.state.yandex.connected, error: P.state.yandex.error || null }; }""")
    ref = [c for c in mock['token_calls'] if 'grant_type=refresh_token' in c['body']]
    print('  refresh:', r1, '| refresh calls:', len(ref))
    assert len(ref) == 1, 'refresh not requested once: %d' % len(ref)
    rp = urllib.parse.parse_qs(ref[0]['body'])
    assert rp.get('refresh_token') == ['ya-refresh-token'] and rp.get('client_id') == ['novera-test-client'] and 'client_secret' not in rp, 'bad refresh request: %r' % rp
    assert r1['token'] == 'ya-access-refreshed' and r1['refresh'] == 'ya-refresh-2' and r1['days'] >= 300 and r1['connected'] and r1['error'] is None, 'refresh result not applied'
    new_calls = mock['api_calls'][n_api:]
    assert new_calls and all(c['auth'] == 'OAuth ya-access-refreshed' for c in new_calls), 'refreshed token not used: %r' % new_calls

    # 5b) refresh failure with truly expired token -> friendly error
    mock['refresh_ok'] = False
    r2 = s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() - 60000 }); try { await P.syncYandex(); return { ok: true }; } catch (e) { return { ok: false, msg: e.message, error: P.state.yandex.error, cfgToken: P.cfg.yandex.token }; } }""")
    print('  refresh failure:', r2)
    assert not r2['ok'] and 'Сессия Яндекса истекла' in r2['msg'], 'expired session not reported'
    assert r2['error'] == r2['msg'], 'state error not set'
    # намеренный 400 от /token в этом шаге — не ошибка приложения
    assert all('400' in e for e in s.errors) and all('oauth.yandex.ru/token' in w for w in s.warnings), 'unexpected console errors: %r %r' % (s.errors, s.warnings)
    s.clear_logs()
    mock['refresh_ok'] = True
    s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() + 86400000 * 300 }); await P.syncYandex(); return 1; }""")
    s.wait(300)

    # 6) disconnect via UI confirm: keeps clientId/proxy only, removes tokens + imported
    s.ev("() => { const b = document.querySelector('#prov-yandex [data-action=\"disconnect-provider\"]'); if (b) b.click(); return !!b; }")
    s.wait(450)
    m_txt = s.ev("() => { const m = document.querySelector('.modal-backdrop .modal'); return m ? m.innerText.replace(/\\n/g, ' | ').slice(0, 140) : null; }")
    print('  disconnect confirm modal:', m_txt)
    assert m_txt and 'Отключить' in m_txt and 'Яндекс Музыка' in m_txt, 'confirm modal not shown'
    s.ev("() => { const b = document.querySelector('.modal-backdrop .modal-ok'); if (b) b.click(); return !!b; }")
    s.wait(650)
    d = s.ev("""() => { const p = NP.providers, cfg = p.cfg.yandex || {}, c = document.querySelector('#prov-yandex');
      return { connected: p.state.yandex.connected, token: cfg.token || null, clientId: cfg.clientId || null, refresh: cfg.refreshToken || null,
               imported: p.state.yandex.imported || null, liveTracks: NP.liveTracks.filter(t => t.provider === 'yandex').length,
               loginBtn: !!(c && c.querySelector('[data-action="yandex-login"]')), inputVal: c ? c.querySelector('[data-provider-field="clientId"]').value : null,
               stored: Object.keys(JSON.parse(localStorage.getItem('novera.provider.yandex') || '{}')), storedImported: localStorage.getItem('novera.provider.yandex.imported'),
               status: ((c.querySelector('.prov-status') || {}).innerText || '').trim() }; }""")
    print('  after disconnect:', d)
    assert not d['connected'] and d['token'] is None and d['refresh'] is None and d['clientId'] == 'novera-test-client', 'disconnect should keep clientId only'
    assert d['imported'] is None and d['liveTracks'] == 0 and d['storedImported'] is None, 'imported data not cleared'
    assert d['loginBtn'] and d['inputVal'] == 'novera-test-client' and 'Не подключено' in d['status'], 'card should offer login again with saved clientId'
    assert set(d['stored']) <= {'clientId', 'proxy'}, 'secrets left in storage: %r' % d['stored']

    # 7) stale/forged state -> rejected, no token exchange
    n_tok = len(mock['token_calls'])
    pg.evaluate("() => { localStorage.setItem('novera.yandex.pkce', JSON.stringify({ verifier: 'v'.repeat(64), state: 'expected-state', ts: Date.now(), clientId: 'novera-test-client', redirect: location.origin + '/' })); return 1; }")
    pg.goto(URL + '?code=forged-code&state=wrong-state#/integrations')
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(900)
    e = s.ev("() => ({ search: location.search, hash: location.hash, connected: NP.providers.state.yandex.connected, pkceLeft: localStorage.getItem('novera.yandex.pkce'), toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 90)) })")
    print('  bad state:', e['search'] == '' and e['hash'] == '#/integrations', '|', e['toasts'])
    assert e['search'] == '' and e['hash'] == '#/integrations' and not e['connected'] and e['pkceLeft'] is None, 'bad state not rejected cleanly'
    assert any('неверный state' in t for t in e['toasts']), 'no state error toast'
    assert len(mock['token_calls']) == n_tok, 'token endpoint must not be called on state mismatch'

    # 8) Yandex returned error=access_denied
    pg.evaluate("() => { localStorage.setItem('novera.yandex.pkce', JSON.stringify({ verifier: 'v'.repeat(64), state: 'st-err', ts: Date.now(), clientId: 'novera-test-client', redirect: location.origin + '/' })); return 1; }")
    pg.goto(URL + '?error=access_denied&error_description=' + urllib.parse.quote('Пользователь отклонил доступ') + '&state=st-err#/integrations')
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(900)
    e2 = s.ev("() => ({ search: location.search, hash: location.hash, pkceLeft: localStorage.getItem('novera.yandex.pkce'), connected: NP.providers.state.yandex.connected, toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 110)) })")
    print('  access_denied:', e2['search'] == '' and e2['hash'] == '#/integrations', '|', e2['toasts'])
    assert e2['search'] == '' and e2['pkceLeft'] is None and not e2['connected'], 'error callback not handled'
    assert any('отменён' in t and 'отклонил доступ' in t for t in e2['toasts']), 'cancel toast with description missing'
    assert len(mock['token_calls']) == n_tok, 'token endpoint must not be called on access_denied'

    # 9) manual token fallback (details -> 「Подключить по токену」)
    n_api2 = len(mock['api_calls'])
    pg.evaluate("""() => { const c = document.querySelector('#prov-yandex'); c.querySelector('details.prov-advanced').open = true; c.querySelector('[data-provider-field="token"]').value = 'manual-ya-token'; c.querySelector('[data-action="connect-yandex-token"]').click(); return 1; }""")
    s.wait(1500)
    f = s.ev("""() => { const p = NP.providers, cfg = p.cfg.yandex || {}, st = p.state.yandex || {}, c = document.querySelector('#prov-yandex');
      return { connected: st.connected, live: st.live, error: st.error || null, token: cfg.token, clientId: cfg.clientId, tracks: NP.liveTracks.filter(t => t.provider === 'yandex').length,
               btn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim(), toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 80)) }; }""")
    last_calls = mock['api_calls'][n_api2:]
    print('  manual token fallback:', json.dumps({k: f[k] for k in f if k != 'toasts'}, ensure_ascii=False), '| calls:', [urllib.parse.urlparse(c['url']).path for c in last_calls], '| auth:', sorted(set(c['auth'] for c in last_calls)))
    assert last_calls and all(c['auth'] == 'OAuth manual-ya-token' for c in last_calls), 'manual token not sent'
    assert f['connected'] and f['live'] and f['error'] is None and f['token'] == 'manual-ya-token' and f['clientId'] == 'novera-test-client' and f['tracks'] == 1, 'manual token connect failed'
    assert 'Синхронизировать' in f['btn'], 'card not updated after manual connect'
    assert any('Яндекс Музыка подключён' in t for t in f['toasts']), 'manual connect toast missing'
    pg.evaluate("() => { NP.providers.disconnect('yandex'); return 1; }")
    s.wait(400)

    for pattern in ('https://oauth.yandex.ru/token', 'https://oauth.yandex.ru/authorize**', 'https://api.music.yandex.net/**'):
        pg.unroute(pattern)
    s.dump('oauth')


def main():
    which = sys.argv[1:] or ['all']
    if 'all' in which:
        which = ['views', 'playback', 'drawers', 'modals', 'themes', 'misc', 'flows', 'oauth']
    with sync_playwright() as p:
        browser = p.chromium.launch(channel='chrome', headless=True, args=[
            '--autoplay-policy=no-user-gesture-required',
            '--mute-audio',
        ])
        ctx = browser.new_context(viewport={'width': 1440, 'height': 900}, device_scale_factor=1)
        pg = ctx.new_page()
        cdp = ctx.new_cdp_session(pg)
        s = Session(pg, cdp)
        try:
            s.boot('#/home')
            pg.evaluate("""() => new Promise((resolve) => {
                try { localStorage.clear(); } catch (e) {}
                try {
                  const req = indexedDB.open('novera-files', 1);
                  req.onupgradeneeded = () => { try { req.result.createObjectStore('files', { keyPath: 'id' }); } catch (e) {} };
                  req.onsuccess = () => {
                    const db = req.result;
                    try {
                      const tx = db.transaction('files', 'readwrite');
                      tx.objectStore('files').clear();
                      tx.oncomplete = () => { try { db.close(); } catch (e) {} resolve(1); };
                      tx.onerror = () => resolve(1);
                    } catch (e) { resolve(1); }
                  };
                  req.onerror = () => resolve(1);
                } catch (e) { resolve(1); }
                setTimeout(() => resolve(1), 1500);
              })""")
            pg.reload()
            pg.wait_for_selector('#app:not(.booting)', timeout=20000)
            pg.wait_for_timeout(1500)
            s.clear_logs()
            fns = {'views': scenario_views, 'playback': scenario_playback, 'drawers': scenario_drawers,
                   'modals': scenario_modals, 'themes': scenario_themes, 'misc': scenario_misc, 'flows': scenario_flows, 'oauth': scenario_oauth}
            for w in which:
                if w in fns:
                    try:
                        fns[w](s)
                    except Exception as exc:
                        print('  !! scenario %s failed: %s' % (w, exc))
                        s.dump(w + ' (after failure)')
        finally:
            browser.close()


if __name__ == '__main__':
    main()
