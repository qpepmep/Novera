# -*- coding: utf-8 -*-
"""
Interactive UI test for Novera (local Chrome via Playwright + CDP screenshots).
Usage:  python tools/uitest.py [views] [playback] [drawers] [modals] [themes] [misc] [all]
Screenshots: %TEMP%/opencode/novera-shots/.
"""
import base64
import hashlib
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
    """Yandex Music Device Flow (вход по коду) + ошибки API 451/CORS + ручной токен.

    Сеть oauth.yandex.ru и api.music.yandex.net замокана через page.route.
    """
    print('== oauth ==')
    pg = s.pg
    YANDEX_MUSIC_CLIENT_ID = '23cabbbdc6cd418abb4b39c32c41195d'
    YANDEX_MUSIC_CLIENT_SECRET = '53bc75238f0c4d08a118e51fe9203300'
    mock = {
        'device_seq': 0,
        'poll_script': ['pending', 'pending', 'ok'],
        'token_calls': [], 'api_calls': [], 'device_calls': [], 'poll_calls': [], 'storage_calls': [], 'cdn_calls': [],
        'refresh_ok': True, 'api_mode': 'ok', 'device_start_error': False, 'stream_format': 'json',
        'access': 'ya-access-token',
    }

    def json_route(route, payload, status=200):
        route.fulfill(status=status, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'application/json; charset=utf-8'},
                      body=json.dumps(payload, ensure_ascii=False))

    def on_device_code(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'content-type', 'Access-Control-Allow-Methods': 'POST, OPTIONS'})
            return
        body = req.post_data or ''
        mock['device_calls'].append(body)
        if mock['device_start_error']:
            json_route(route, {'error': 'invalid_client', 'error_description': 'Client not found'}, status=400)
            return
        mock['device_seq'] += 1
        json_route(route, {
            'device_code': 'device-code-%d' % mock['device_seq'],
            'user_code': 'testcode%d' % mock['device_seq'],
            'verification_url': 'https://ya.ru/device',
            'interval': 1, 'expires_in': 300,
        })

    def on_token(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'content-type', 'Access-Control-Allow-Methods': 'POST, OPTIONS'})
            return
        body = req.post_data or ''
        mock['token_calls'].append(body)
        params = urllib.parse.parse_qs(body)
        grant = (params.get('grant_type') or [''])[0]
        if grant == 'refresh_token':
            if not mock['refresh_ok']:
                json_route(route, {'error': 'invalid_grant', 'error_description': 'Token revoked'}, status=400)
            else:
                json_route(route, {'access_token': 'ya-access-refreshed', 'refresh_token': 'ya-refresh-2', 'expires_in': 31536000, 'token_type': 'bearer'})
            return
        if grant == 'device_code':
            mock['poll_calls'].append(params)
            script = mock['poll_script']
            step = script.pop(0) if len(script) > 1 else (script[0] if script else 'pending')
            if step == 'pending':
                json_route(route, {'error': 'authorization_pending'}, status=400)
            elif step == 'slow_down':
                json_route(route, {'error': 'slow_down', 'interval': 1}, status=400)
            elif step == 'expired':
                json_route(route, {'error': 'expired_token'}, status=400)
            elif step == 'denied':
                json_route(route, {'error': 'access_denied', 'error_description': 'Пользователь отклонил доступ'}, status=400)
            elif step == 'error':
                json_route(route, {'error': 'invalid_grant', 'error_description': 'Device code revoked'}, status=400)
            else:
                json_route(route, {'access_token': mock['access'], 'refresh_token': 'ya-refresh-token', 'expires_in': 31536000, 'token_type': 'bearer'})
            return
        json_route(route, {'error': 'unsupported_grant_type'}, status=400)

    def on_api(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'authorization, accept-language', 'Access-Control-Allow-Methods': 'GET, OPTIONS'})
            return
        mock['api_calls'].append({'method': req.method, 'url': req.url, 'auth': (req.headers or {}).get('authorization', '')})
        path = urllib.parse.urlparse(req.url).path
        mode = mock['api_mode']
        if path == '/account/status':
            if mode == 'anon':
                json_route(route, {'result': {'account': {'now': '2026-12-21T00:00:00+00:00', 'region': 10000, 'serviceAvailable': False}}})
            else:
                json_route(route, {'result': {'account': {'uid': 12345, 'login': 'novera-tester', 'displayName': 'Тестер Яндекс', 'avatarUrl': ''}}})
        elif mode == 'geo451':
            json_route(route, {'invocationInfo': {'req-id': 'test'}, 'error': {'name': 'Unavailable For Legal Reasons', 'message': ''}}, status=451)
        elif path == '/users/12345/playlists/list':
            json_route(route, {'result': [{'kind': 3, 'title': 'Мой плейлист', 'description': 'Из теста'}]})
        elif path == '/users/12345/playlists/3':
            json_route(route, {'result': {'tracks': [{'track': {'id': 555, 'title': 'Тестовый трек', 'artists': [{'name': 'Артист Тест'}], 'albums': [{'id': 77, 'title': 'Альбом Тест'}], 'durationMs': 200000}}]}})
        elif path == '/tracks/555/download-info':
            if mock.get('stream_preview'):
                json_route(route, {'result': [
                    {'codec': 'mp3', 'bitrateInKbps': 128, 'preview': True, 'downloadInfoUrl': 'https://storage.mds.yandex.net/get-download-info/preview'},
                ]})
            elif mode == 'stream403':
                json_route(route, {'error': 'access denied'}, status=403)
            else:
                json_route(route, {'result': [
                    {'codec': 'mp3', 'bitrateInKbps': 192, 'preview': False, 'downloadInfoUrl': 'https://storage.mds.yandex.net/get-download-info/192'},
                    {'codec': 'mp3', 'bitrateInKbps': 320, 'preview': False, 'downloadInfoUrl': 'https://storage.mds.yandex.net/get-download-info/320'},
                    {'codec': 'flac', 'bitrateInKbps': 1411, 'preview': True, 'downloadInfoUrl': 'https://storage.mds.yandex.net/get-download-info/flac'},
                ]})
        else:
            json_route(route, {'error': 'unexpected path', 'path': path}, status=400)

    STREAM_PATH = '/music/test.mp3'
    STREAM_TS = '1700000000'
    STREAM_S = 'abcdef0123456789abcdef0123456789'  # как у Яндекса: 32 hex-символа, MD5 считается в 2 блока
    STREAM_SIGN = hashlib.md5(('XGRlBW9FXlekgbPrRHuSiA' + STREAM_PATH[1:] + STREAM_S).encode('utf-8')).hexdigest()
    STREAM_URL = 'https://strm-test.strm.yandex.net/get-mp3/%s/%s%s' % (STREAM_SIGN, STREAM_TS, STREAM_PATH)

    def on_storage(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'content-type', 'Access-Control-Allow-Methods': 'GET, OPTIONS'})
            return
        mock['storage_calls'].append(req.url)
        path = urllib.parse.urlparse(req.url).path
        if mock['stream_format'] == 'xml':
            body = ('<?xml version="1.0" encoding="UTF-8"?><download-info><host>strm-test.strm.yandex.net</host>'
                    '<path>%s</path><ts>%s</ts><s>%s</s></download-info>' % (STREAM_PATH, STREAM_TS, STREAM_S))
            route.fulfill(status=200, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'text/xml; charset=utf-8'}, body=body)
            return
        if path.endswith('/320'):
            json_route(route, {'host': 'strm-test.strm.yandex.net', 'path': STREAM_PATH, 'ts': STREAM_TS, 's': STREAM_S})
        elif path.endswith('/preview'):
            json_route(route, {'host': 'strm-test.strm.yandex.net', 'path': STREAM_PATH, 'ts': STREAM_TS, 's': STREAM_S})
        elif path.endswith('/192'):
            json_route(route, {'host': 'strm-low.strm.yandex.net', 'path': '/music/low.mp3', 'ts': STREAM_TS, 's': 'low'})
        else:
            json_route(route, {'error': 'unexpected storage path', 'path': path}, status=404)

    with open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'assets', 'audio', 'aurora-drift.mp3'), 'rb') as _f:
        MP3_BYTES = _f.read()

    def on_cdn(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'range', 'Access-Control-Allow-Methods': 'GET, HEAD, OPTIONS'})
            return
        mock['cdn_calls'].append(req.url)
        if mock.get('cdn_fail'):
            route.fulfill(status=410, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'text/plain'}, body='gone')
            return
        route.fulfill(status=200, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'audio/mpeg', 'Accept-Ranges': 'bytes', 'Content-Length': str(len(MP3_BYTES))}, body=MP3_BYTES)

    pg.route('https://oauth.yandex.ru/device/code', on_device_code)
    pg.route('https://oauth.yandex.ru/token', on_token)
    pg.route('https://api.music.yandex.net/**', on_api)
    pg.route('https://storage.mds.yandex.net/**', on_storage)
    pg.route('https://strm-test.strm.yandex.net/**', on_cdn)
    pg.route('https://strm-low.strm.yandex.net/**', on_cdn)

    def modal_state():
        return s.ev("""() => {
          const m = document.querySelector('.modal-backdrop .modal.device-modal');
          if (!m) return null;
          const link = m.querySelector('.device-open');
          const st = m.querySelector('[data-device-status]');
          return {
            code: ((m.querySelector('[data-device-code]') || {}).textContent || '').trim(),
            title: ((m.querySelector('.modal-heading h2') || {}).textContent || '').trim(),
            status: ((m.querySelector('[data-device-status-text]') || {}).textContent || '').trim(),
            statusClass: st ? st.className : '',
            timer: ((m.querySelector('[data-device-timer]') || {}).textContent || '').trim(),
            link: link ? { href: link.getAttribute('href'), target: link.getAttribute('target') } : null,
            copy: !!m.querySelector('[data-device-copy]'),
            cancel: !!m.querySelector('[data-device-cancel]'),
            retry: !!m.querySelector('[data-device-retry]'),
            expiredBox: !!(m.querySelector('.device-code-box.expired')),
            activeSteps: m.querySelectorAll('.device-steps li.active').length,
            opened: window.__opened || [],
          };
        }""")

    def toasts():
        return s.ev("() => [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 170))")

    def clear_toasts():
        s.ev("() => { [...document.querySelectorAll('#toasts .toast')].forEach(t => t.remove()); return 1; }")

    # 1) Yandex card UI: only device-code login, no Client ID / redirect URI
    s.go('#/integrations', 650)
    info = s.ev("""() => {
      const c = document.querySelector('#prov-yandex');
      if (!c) return null;
      return {
        status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(),
        loginBtn: !!c.querySelector('[data-action="yandex-login"]'),
        clientInput: !!c.querySelector('[data-provider-field="clientId"]'),
        readonly: !!c.querySelector('.field.readonly'),
        hint: ((c.querySelector('.oauth-head small') || {}).innerText || '').trim(),
        details: !!c.querySelector('details.prov-advanced'),
        tokenFallback: !!c.querySelector('[data-action="connect-yandex-token"]'),
        proxyField: !!c.querySelector('[data-provider-field="proxy"]'),
        tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim(),
        link: (c.querySelector('.prov-actions a[href="https://ya.ru/device"]') || {}).href || '',
        hasOldApi: typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined',
      };
    }""")
    print('  yandex card:', json.dumps(info, ensure_ascii=False))
    assert info and info['loginBtn'] and info['details'] and info['tokenFallback'] and info['proxyField'], 'yandex login UI missing'
    assert not info['clientInput'] and not info['readonly'], 'legacy Client ID / redirect URI fields must be gone'
    assert 'код' in info['hint'].lower() and 'ya.ru/device' in info['hint'].lower(), 'device flow hint missing: %r' % info['hint']
    assert 'код' in info['tag'].lower() and 'pkce' not in info['tag'].lower(), 'tag should mention device code: %r' % info['tag']
    assert info['link'] == 'https://ya.ru/device', 'ya.ru/device link missing in card: %r' % info['link']
    assert not info['hasOldApi'], 'old PKCE methods should be removed'
    s.ev("() => { document.querySelector('#prov-yandex').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(350)
    s.shot('oauth-yandex-card')

    # 2) migration: old custom-app PKCE token is invalid for Music API and must be dropped
    old_cfg = {
        'clientId': '194391ed8f5644169fa04d21e50e4a29', 'token': 'old-custom-app-token', 'refreshToken': 'old-refresh',
        'expiresAt': int(time.time() * 1000) + 31536000000, 'oauth': True, 'connected': True, 'proxy': 'https://proxy.example/',
    }
    s.ev("""(old) => {
      localStorage.setItem('novera.provider.yandex', JSON.stringify(old));
      localStorage.setItem('novera.provider.yandex.imported', JSON.stringify({ user: { name: 'Старый аккаунт' }, tracks: [{ id: 'yandex:1', provider: 'yandex', title: 'Старый трек' }], playlists: [] }));
      localStorage.setItem('novera.yandex.pkce', JSON.stringify({ verifier: 'v', state: 's', ts: Date.now() }));
      return 1;
    }""", old_cfg)
    pg.reload()
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(1400)
    mig = s.ev("""() => {
      const p = NP.providers, cfg = p.cfg.yandex || {}, st = p.state.yandex || {}, c = document.querySelector('#prov-yandex');
      return {
        keys: Object.keys(cfg), token: cfg.token || null, proxy: cfg.proxy || null, method: cfg.method || null,
        connected: !!st.connected, imported: st.imported || null, error: st.error || null,
        liveTracks: NP.liveTracks.filter(t => t.provider === 'yandex').length,
        pkce: localStorage.getItem('novera.yandex.pkce'), storedImported: localStorage.getItem('novera.provider.yandex.imported'),
        status: c ? ((c.querySelector('.prov-status') || {}).innerText || '').trim() : '',
        loginBtn: !!(c && c.querySelector('[data-action="yandex-login"]')),
        proxyVal: c ? c.querySelector('[data-provider-field="proxy"]').value : null,
      };
    }""")
    print('  migration from custom-app token:', mig)
    assert mig['token'] is None and mig['method'] is None and mig['keys'] == ['proxy'] and mig['proxy'] == 'https://proxy.example/', 'old custom-app token not invalidated: %r' % mig
    assert not mig['connected'] and mig['imported'] is None and mig['liveTracks'] == 0 and mig['pkce'] is None and mig['storedImported'] is None, 'stale yandex data not cleared'
    assert mig['loginBtn'] and mig['proxyVal'] == 'https://proxy.example/' and 'Не подключено' in mig['status'], 'card state wrong after migration'
    # очищаем proxy, чтобы дальнейшие запросы шли напрямую в замоканный API
    s.ev("() => { localStorage.removeItem('novera.provider.yandex'); return 1; }")
    pg.reload()
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(1300)
    s.ev("() => { window.__opened = []; window.open = (u) => { window.__opened.push(String(u)); return null; }; location.hash = '#/integrations'; return 1; }")
    s.wait(650)
    s.clear_logs()
    clear_toasts()

    # 3) Device Flow: start -> modal with code -> pending polls -> confirmed -> sync
    mock['poll_script'] = ['pending', 'pending', 'ok']
    n_dev0, n_tok0, n_api0 = len(mock['device_calls']), len(mock['token_calls']), len(mock['api_calls'])
    s.ev("() => { document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_selector('.modal-backdrop .modal.device-modal [data-device-code]', timeout=8000)
    s.wait(250)
    m0 = modal_state()
    print('  device modal opened:', {k: m0[k] for k in ('code', 'title', 'status', 'timer', 'link', 'copy', 'cancel')}, '| opened =', m0['opened'])
    assert m0['code'] == 'testcode1' and m0['title'] == 'Вход через Яндекс', 'device modal content wrong: %r' % m0
    assert m0['link'] == {'href': 'https://ya.ru/device', 'target': '_blank'}, 'ya.ru/device button wrong: %r' % m0['link']
    assert m0['copy'] and m0['cancel'] and not m0['retry'], 'device modal buttons missing'
    assert m0['opened'] == ['https://ya.ru/device'], 'browser was not opened automatically: %r' % m0['opened']
    assert m0['timer'] and ':' in m0['timer'], 'countdown timer missing: %r' % m0['timer']
    dc = urllib.parse.parse_qs(mock['device_calls'][n_dev0])
    print('  device/code request:', {k: (dc.get(k) or [''])[0][:44] for k in ['client_id', 'device_id', 'device_name']})
    assert dc.get('client_id') == [YANDEX_MUSIC_CLIENT_ID] and dc.get('device_name') == ['Novera'], 'device/code params wrong: %r' % dc
    assert (dc.get('device_id') or [''])[0].startswith('novera-'), 'device_id not generated: %r' % dc.get('device_id')
    assert 'device-code-1' not in s.ev("() => JSON.stringify(localStorage)"), 'device_code must not be persisted'
    # первый опрос прошёл (pending), модалка всё ещё открыта
    s.wait(1100)
    m1 = modal_state()
    polls_mid = len(mock['poll_calls'])
    print('  mid-flow:', {'polls': polls_mid, 'status': m1 and m1['status'], 'steps': m1 and m1['activeSteps'], 'open': bool(m1)})
    assert m1 is not None, 'device modal closed while pending'
    assert polls_mid >= 1, 'token endpoint was not polled'
    pp = mock['poll_calls'][0]
    assert pp.get('grant_type') == ['device_code'] and pp.get('code') == ['device-code-1'], 'device poll params wrong: %r' % pp
    assert pp.get('client_id') == [YANDEX_MUSIC_CLIENT_ID] and pp.get('client_secret') == [YANDEX_MUSIC_CLIENT_SECRET], 'official client creds not used in device poll'
    s.shot('oauth-device-modal')
    pg.wait_for_function("() => NP.providers.state.yandex.live && !document.querySelector('.device-modal')", timeout=15000)
    s.wait(400)
    post = s.ev("""() => {
      const p = NP.providers, cfg = p.cfg.yandex || {}, st = p.state.yandex || {}, imp = st.imported || {};
      const c = document.querySelector('#prov-yandex');
      return {
        connected: !!st.connected, live: !!st.live, error: st.error || null,
        user: st.user && (st.user.name || st.user.login), uid: st.user && st.user.id,
        token: cfg.token || null, refresh: cfg.refreshToken || null, method: cfg.method || null, oauth: !!cfg.oauth,
        clientId: cfg.clientId || null, keys: Object.keys(cfg).sort(),
        expiresDays: cfg.expiresAt ? Math.round((cfg.expiresAt - Date.now()) / 86400000) : 0,
        tracks: (imp.tracks || []).map(t => t.title + ' — ' + t.artist + ' [' + t.provider + ':' + t.providerId + ']'),
        playlists: (imp.playlists || []).map(pl => pl.title + ':' + pl.trackIds.length),
        liveTracks: NP.liveTracks.filter(t => t.provider === 'yandex').map(t => t.title),
        modalLeft: !!document.querySelector('.device-modal'),
        cardConnected: !!(c && c.classList.contains('connected')),
        cardBtn: c ? ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim() : '',
        cardStatus: c ? ((c.querySelector('.prov-status') || {}).innerText || '').trim() : '',
        cardWarn: c ? ((c.querySelector('.inline-note.warn') || {}).innerText || '').trim() : '',
        toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 110)),
      };
    }""")
    print('  after device login:', json.dumps({k: post[k] for k in post if k != 'toasts'}, ensure_ascii=False))
    print('  toasts:', post['toasts'])
    assert post['connected'] and post['live'] and post['error'] is None, 'yandex not connected/live after device flow'
    assert post['user'] == 'Тестер Яндекс' and post['uid'] == 12345, 'account not loaded: %r' % post.get('user')
    assert post['token'] == 'ya-access-token' and post['refresh'] == 'ya-refresh-token' and post['method'] == 'device' and post['oauth'], 'tokens not saved properly'
    assert post['clientId'] is None and post['keys'] == ['connected', 'expiresAt', 'method', 'oauth', 'refreshToken', 'token'], 'unexpected saved yandex config: %r' % post['keys']
    assert post['expiresDays'] >= 300, 'expiry not saved'
    assert post['tracks'] and 'Тестовый трек' in post['tracks'][0] and 'yandex:555' in post['tracks'][0] and 'Артист Тест' in post['tracks'][0], 'tracks not imported: %r' % post['tracks']
    assert post['playlists'] == ['Мой плейлист:1'], 'playlists not imported: %r' % post['playlists']
    assert post['liveTracks'] == ['Тестовый трек'], 'liveTracks not updated'
    assert not post['modalLeft'], 'device modal should close after success'
    assert post['cardConnected'] and 'Синхронизировать' in post['cardBtn'] and 'Тестер Яндекс' in post['cardStatus'] and not post['cardWarn'], 'card did not re-render connected: %r / %r / %r' % (post['cardBtn'], post['cardStatus'], post['cardWarn'])
    assert any('Яндекс Музыка подключена' in t and 'Импортировано треков: 1' in t for t in post['toasts']), 'success toast missing: %r' % post['toasts']
    dev_tok = [c for c in mock['token_calls'][n_tok0:] if 'grant_type=device_code' in c]
    assert len(dev_tok) == 3, 'expected 3 device polls (pending, pending, ok), got %d' % len(dev_tok)
    for tc in dev_tok:
        tp = urllib.parse.parse_qs(tc)
        assert tp.get('code') == ['device-code-1'] and tp.get('client_id') == [YANDEX_MUSIC_CLIENT_ID] and tp.get('client_secret') == [YANDEX_MUSIC_CLIENT_SECRET], 'bad device token request: %r' % tp
    paths = [urllib.parse.urlparse(c['url']).path for c in mock['api_calls'][n_api0:]]
    print('  api calls:', paths, '| auth:', sorted(set(c['auth'] for c in mock['api_calls'][n_api0:])))
    assert paths == ['/account/status', '/users/12345/playlists/list', '/users/12345/playlists/3'], 'unexpected API sequence: %r' % paths
    assert all(c['auth'] == 'OAuth ya-access-token' for c in mock['api_calls'][n_api0:]), 'Authorization header wrong'
    s.ev("() => { document.querySelector('#prov-yandex').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(350)
    s.shot('oauth-yandex-connected')
    s.clear_logs()  # 400-ответы authorization_pending — ожидаемый шум консоли
    clear_toasts()

    # 3b) поток Яндекс Музыки: download-info -> storage JSON -> подписанная ссылка get-mp3 -> воспроизведение
    n_api_s = len(mock['api_calls'])
    play = s.ev("""() => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); if (!t) return null;
      const can = NP.providers.canPlay(t); NP.player.playContext([t], 0); return { can, id: t.id, title: t.title }; }""")
    print('  play yandex track:', play)
    assert play and play['can'] is True and play['id'] == 'yandex:555', 'yandex track must be playable: %r' % play
    pg.wait_for_function("() => NP.player.state.playing && NP.audio.activeDeck().el.currentTime > 0.35", timeout=15000)
    st_ya = s.ev("""() => { const t = NP.player.current(), d = NP.audio.activeDeck(), el = d.el;
      return { title: t.title, src: t.src || null, stream: t._streamUrl || null, preview: !!t._preview, playing: NP.player.state.playing, paused: el.paused, mode: d.mode,
               time: el.currentTime, dur: el.duration, ready: el.readyState, pbTitle: document.querySelector('#pb-title').innerText }; }""")
    print('  yandex playback:', json.dumps(st_ya, ensure_ascii=False))
    assert st_ya['src'] == STREAM_URL and st_ya['stream'] == STREAM_URL, 'signed get-mp3 URL wrong: %r != %r' % (st_ya['src'], STREAM_URL)
    assert st_ya['playing'] and not st_ya['paused'] and st_ya['time'] > 0.35 and st_ya['ready'] >= 2, 'yandex stream did not play: %r' % st_ya
    assert st_ya['preview'] is False, 'non-preview stream flagged as preview'
    assert st_ya['title'] == 'Тестовый трек' and 'Тестовый трек' in st_ya['pbTitle'], 'player bar should show yandex track'
    calls_s = mock['api_calls'][n_api_s:]
    print('  stream api calls:', [urllib.parse.urlparse(c['url']).path for c in calls_s], '| storage:', mock['storage_calls'], '| cdn:', mock['cdn_calls'])
    assert [urllib.parse.urlparse(c['url']).path for c in calls_s] == ['/tracks/555/download-info'], 'download-info should be requested once: %r' % calls_s
    assert calls_s[0]['auth'] == 'OAuth ya-access-token', 'download-info auth header wrong'
    assert len(mock['storage_calls']) == 1 and 'get-download-info/320' in mock['storage_calls'][0] and 'format=json' in mock['storage_calls'][0], 'best mp3 (320) json info not requested: %r' % mock['storage_calls']
    assert mock['cdn_calls'] and mock['cdn_calls'][0].startswith('https://strm-test.strm.yandex.net/get-mp3/%s/%s' % (STREAM_SIGN, STREAM_TS)), 'cdn url not requested: %r' % mock['cdn_calls']
    s.shot('oauth-yandex-playing')
    s.ev("() => { NP.audio.pause(); return 1; }")
    s.clear_logs()
    clear_toasts()

    # 3c) XML-ответ storage (fallback) + кэш ссылки (повторный resolve не дёргает сеть)
    mock['stream_format'] = 'xml'
    n_st, n_api_c = len(mock['storage_calls']), len(mock['api_calls'])
    xml_res = s.ev("""async () => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); t._streamAt = 0; t._streamUrl = null; t.src = null;
      const u = await NP.providers.resolveStream(t); const again = await NP.providers.resolveStream(t); return { u, again, src: t.src, preview: !!t._preview }; }""")
    print('  xml fallback:', xml_res, '| storage +', len(mock['storage_calls']) - n_st, '| api +', len(mock['api_calls']) - n_api_c)
    assert xml_res['u'] == STREAM_URL and xml_res['again'] == STREAM_URL and xml_res['src'] == STREAM_URL and xml_res['preview'] is False, 'xml fallback failed: %r' % xml_res
    assert len(mock['storage_calls']) - n_st == 1 and len(mock['api_calls']) - n_api_c == 1, 'cached stream URL should be reused'
    mock['stream_format'] = 'json'
    s.clear_logs()

    # 3d) 451 при получении потока (VPN) -> понятная ошибка
    mock['api_mode'] = 'geo451'
    r451 = s.ev("""async () => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); t._streamAt = 0; t._streamUrl = null; t.src = null;
      try { await NP.providers.resolveStream(t); return { ok: true }; } catch (e) { return { ok: false, msg: String(e.message || e) }; } }""")
    print('  stream under 451:', r451)
    assert not r451['ok'] and 'HTTP 451' in r451['msg'] and 'VPN' in r451['msg'], '451 stream message wrong: %r' % r451
    mock['api_mode'] = 'ok'
    s.clear_logs()
    clear_toasts()

    # 3e) только предпросмотр (preview: true) -> трек играет, показывается предупреждение
    mock['stream_preview'] = True
    prev = s.ev("""async () => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); t._streamAt = 0; t._streamUrl = null; t.src = null; t._previewNotified = false;
      const u = await NP.providers.resolveStream(t);
      return { u, preview: !!t._preview, notified: !!t._previewNotified, toasts: [...document.querySelectorAll('#toasts .toast')].map(x => x.innerText.replace(/\\n/g, ' | ').slice(0, 140)) }; }""")
    print('  preview stream:', prev)
    assert prev['u'] == STREAM_URL and prev['preview'] is True and prev['notified'], 'preview stream not flagged: %r' % prev
    assert any('предпросмотр' in t and 'Яндекс Плюс' in t for t in prev['toasts']), 'preview toast missing: %r' % prev['toasts']
    mock['stream_preview'] = False
    s.clear_logs()
    clear_toasts()

    # 3f) 403 на download-info (нет Плюса / трек запрещён) -> понятная ошибка в тосте, playing = false
    mock['api_mode'] = 'stream403'
    deny = s.ev("""() => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); t._streamAt = 0; t._streamUrl = null; t.src = null;
      NP.player.playContext([t], 0); return { playing: NP.player.state.playing }; }""")
    pg.wait_for_function("() => [...document.querySelectorAll('#toasts .toast')].some(t => t.innerText.indexOf('Яндекс не отдал поток') >= 0)", timeout=8000)
    deny2 = s.ev("""() => ({ playing: NP.player.state.playing, toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 200)) })""")
    print('  stream 403:', deny2)
    assert deny2['playing'] is False, 'playing must be false when stream is denied: %r' % deny2
    assert any('Яндекс не отдал поток' in t and 'HTTP 403' in t and 'Плюс' in t for t in deny2['toasts']), '403 toast wrong: %r' % deny2['toasts']
    assert any('Открыть' in t for t in deny2['toasts']), 'external action missing in toast: %r' % deny2['toasts']
    mock['api_mode'] = 'ok'
    s.clear_logs()
    clear_toasts()

    # 3g) устаревшая ссылка CDN (410) -> ошибка сбрасывает поток, повторный Play получает свежую ссылку
    mock['cdn_fail'] = True
    s.ev("() => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); t._streamAt = 0; t._streamUrl = null; t.src = null; NP.player.playContext([t], 0); return 1; }")
    pg.wait_for_function("() => !NP.player.state.playing && !!NP.audio.activeDeck().el.error", timeout=10000)
    s.wait(350)
    stale = s.ev("""() => { const t = NP.liveTracks.find((x) => x.provider === 'yandex'); return { src: t.src || null, stream: t._streamUrl || null, streamAt: t._streamAt || 0,
      toasts: [...document.querySelectorAll('#toasts .toast')].map(x => x.innerText.replace(/\\n/g, ' | ').slice(0, 160)) }; }""")
    print('  cdn 410:', stale)
    assert stale['src'] is None and stale['stream'] is None and stale['streamAt'] == 0, 'stale yandex stream was not invalidated: %r' % stale
    assert any('Ошибка воспроизведения' in t for t in stale['toasts']), 'audio error toast missing: %r' % stale['toasts']
    mock['cdn_fail'] = False
    n_st, n_api_c = len(mock['storage_calls']), len(mock['api_calls'])
    s.clear_logs()
    clear_toasts()
    s.ev("() => { NP.player.toggle(); return 1; }")
    pg.wait_for_function("() => NP.player.state.playing && NP.audio.activeDeck().el.currentTime > 0.3", timeout=15000)
    rec2 = s.ev("""() => { const t = NP.player.current(), el = NP.audio.activeDeck().el; return { src: t.src || null, playing: NP.player.state.playing, paused: el.paused, time: el.currentTime, toasts: [...document.querySelectorAll('#toasts .toast')].map(x => x.innerText.replace(/\\n/g, ' | ').slice(0, 120)) }; }""")
    print('  retry after 410:', rec2, '| storage +', len(mock['storage_calls']) - n_st, '| api +', len(mock['api_calls']) - n_api_c)
    assert rec2['src'] == STREAM_URL and rec2['playing'] and not rec2['paused'] and rec2['time'] > 0.3, 'yandex track did not recover after cdn error: %r' % rec2
    assert len(mock['storage_calls']) - n_st == 1 and len(mock['api_calls']) - n_api_c == 1, 'fresh stream was not requested after cdn error'
    s.ev("() => { NP.audio.pause(); return 1; }")
    s.clear_logs()
    clear_toasts()

    # 4) HTTP 451 (VPN/geoblock) -> понятная ошибка в поиске, синхронизации и карточке
    mock['api_mode'] = 'geo451'
    sr = s.ev("async () => { const r = await NP.providers.search('тест', ['yandex']); return { list: r.yandex.length, err: r.yandexError || null }; }")
    print('  search under 451:', sr)
    assert sr['list'] == 0 and 'HTTP 451' in (sr['err'] or '') and 'VPN' in sr['err'], 'search 451 message wrong: %r' % sr
    n_api_451 = len(mock['api_calls'])
    s.ev("() => { document.querySelector('#prov-yandex [data-action=\"sync-provider\"]').click(); return 1; }")
    pg.wait_for_function("() => { const e = NP.providers.state.yandex.error || ''; return e.indexOf('HTTP 451') >= 0 && !document.querySelector('#prov-yandex .is-loading'); }", timeout=8000)
    s.wait(350)
    e451 = s.ev("""() => { const p = NP.providers, c = document.querySelector('#prov-yandex'); const st = p.state.yandex;
      return { error: st.error, connected: st.connected, live: st.live, status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(),
               warn: ((c.querySelector('.inline-note.warn') || {}).innerText || '').trim(), syncBtn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim(),
               toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 140)) }; }""")
    print('  sync under 451:', json.dumps({k: e451[k] for k in e451 if k != 'toasts'}, ensure_ascii=False))
    print('  toasts:', e451['toasts'])
    assert e451['error'] and 'HTTP 451' in e451['error'] and 'VPN' in e451['error'], '451 error not set: %r' % e451['error']
    assert e451['connected'] and e451['live'] is False and 'Ошибка' in e451['status'], 'card status should be Ошибка: %r' % e451
    assert 'HTTP 451' in e451['warn'] and 'VPN' in e451['warn'], '451 note missing in card: %r' % e451['warn']
    assert 'Синхронизировать' in e451['syncBtn'], 'sync button missing after 451'
    assert any('Не удалось синхронизировать Яндекс Музыка' in t and 'HTTP 451' in t for t in e451['toasts']), '451 toast missing: %r' % e451['toasts']
    calls_451 = mock['api_calls'][n_api_451:]
    assert [urllib.parse.urlparse(c['url']).path for c in calls_451] == ['/account/status', '/users/12345/playlists/list'], '451 sync should stop at playlists/list: %r' % calls_451
    s.ev("() => { document.querySelector('#prov-yandex').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(300)
    s.shot('oauth-yandex-451')
    s.clear_logs()
    clear_toasts()
    # 451 ушёл (VPN выключен) -> повторная синхронизация восстанавливает карточку
    mock['api_mode'] = 'ok'
    s.ev("() => { document.querySelector('#prov-yandex [data-action=\"sync-provider\"]').click(); return 1; }")
    pg.wait_for_function("() => !NP.providers.state.yandex.error && NP.providers.state.yandex.live && !document.querySelector('#prov-yandex .is-loading')", timeout=8000)
    s.wait(400)
    rec = s.ev("() => { const c = document.querySelector('#prov-yandex'); return { error: NP.providers.state.yandex.error, live: NP.providers.state.yandex.live, warn: !!c.querySelector('.inline-note.warn'), status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(), btn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim() }; }")
    print('  sync recovered:', rec)
    assert rec['error'] is None and rec['live'] and not rec['warn'] and 'Синхронизировать' in rec['btn'], 'sync did not recover after 451: %r' % rec
    s.clear_logs()
    clear_toasts()

    # 5) token refresh uses official client credentials
    n_api, n_tok = len(mock['api_calls']), len(mock['token_calls'])
    r1 = s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() - 5000 }); await P.syncYandex(); const cfg = P.cfg.yandex; return { token: cfg.token, refresh: cfg.refreshToken, days: Math.round((cfg.expiresAt - Date.now()) / 86400000), connected: P.state.yandex.connected, error: P.state.yandex.error || null }; }""")
    ref = [c for c in mock['token_calls'][n_tok:] if 'grant_type=refresh_token' in c]
    print('  refresh:', r1, '| refresh calls:', len(ref))
    assert len(ref) == 1, 'refresh not requested once: %d' % len(ref)
    rp = urllib.parse.parse_qs(ref[0])
    assert rp.get('refresh_token') == ['ya-refresh-token'] and rp.get('client_id') == [YANDEX_MUSIC_CLIENT_ID] and rp.get('client_secret') == [YANDEX_MUSIC_CLIENT_SECRET], 'bad refresh request: %r' % rp
    assert r1['token'] == 'ya-access-refreshed' and r1['refresh'] == 'ya-refresh-2' and r1['days'] >= 300 and r1['connected'] and r1['error'] is None, 'refresh result not applied'
    new_calls = mock['api_calls'][n_api:]
    assert new_calls and all(c['auth'] == 'OAuth ya-access-refreshed' for c in new_calls), 'refreshed token not used: %r' % new_calls
    # 5b) refresh failure with truly expired token -> friendly error
    mock['refresh_ok'] = False
    r2 = s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() - 60000 }); try { await P.syncYandex(); return { ok: true }; } catch (e) { return { ok: false, msg: e.message, error: P.state.yandex.error, cfgToken: P.cfg.yandex.token, live: P.state.yandex.live }; } }""")
    print('  refresh failure:', r2)
    assert not r2['ok'] and 'Сессия Яндекса истекла' in r2['msg'], 'expired session not reported'
    assert r2['error'] == r2['msg'] and r2['live'] is False, 'state error/live not set'
    assert all('400' in e for e in s.errors) and all('oauth.yandex.ru/token' in w for w in s.warnings), 'unexpected console errors: %r %r' % (s.errors, s.warnings)
    s.clear_logs()
    mock['refresh_ok'] = True
    s.ev("""async () => { const P = NP.providers; P.save('yandex', { expiresAt: Date.now() + 86400000 * 300 }); await P.syncYandex(); return 1; }""")
    s.wait(400)
    clear_toasts()

    # 6) disconnect via UI confirm: removes config entirely (no clientId anymore)
    s.ev("() => { const b = document.querySelector('#prov-yandex [data-action=\"disconnect-provider\"]'); if (b) b.click(); return !!b; }")
    s.wait(450)
    m_txt = s.ev("() => { const m = document.querySelector('.modal-backdrop .modal'); return m ? m.innerText.replace(/\\n/g, ' | ').slice(0, 140) : null; }")
    print('  disconnect confirm modal:', m_txt)
    assert m_txt and 'Отключить' in m_txt and 'Яндекс Музыка' in m_txt, 'confirm modal not shown'
    s.ev("() => { const b = document.querySelector('.modal-backdrop .modal-ok'); if (b) b.click(); return !!b; }")
    s.wait(700)
    d = s.ev("""() => { const p = NP.providers, cfg = p.cfg.yandex || {}, c = document.querySelector('#prov-yandex');
      return { connected: p.state.yandex.connected, keys: Object.keys(cfg), token: cfg.token || null, refresh: cfg.refreshToken || null, method: cfg.method || null,
               imported: p.state.yandex.imported || null, liveTracks: NP.liveTracks.filter(t => t.provider === 'yandex').length,
               loginBtn: !!(c && c.querySelector('[data-action="yandex-login"]')), hasClientInput: !!(c && c.querySelector('[data-provider-field="clientId"]')),
               stored: localStorage.getItem('novera.provider.yandex'), storedImported: localStorage.getItem('novera.provider.yandex.imported'),
               status: ((c.querySelector('.prov-status') || {}).innerText || '').trim() }; }""")
    print('  after disconnect:', d)
    assert not d['connected'] and d['keys'] == [] and d['stored'] is None, 'disconnect should remove yandex config entirely: %r' % d
    assert d['imported'] is None and d['liveTracks'] == 0 and d['storedImported'] is None, 'imported data not cleared'
    assert d['loginBtn'] and not d['hasClientInput'] and 'Не подключено' in d['status'], 'card should offer login again'
    s.clear_logs()
    clear_toasts()

    # 7a) cancel: closes modal, stops polling, no error
    mock['poll_script'] = ['pending']
    n_dev, n_tok = len(mock['device_calls']), len(mock['token_calls'])
    s.ev("() => { window.__opened = []; document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_selector('.modal-backdrop .modal.device-modal [data-device-code]', timeout=8000)
    s.wait(200)
    s.ev("() => { document.querySelector('.modal.device-modal [data-device-cancel]').click(); return 1; }")
    pg.wait_for_function("() => !document.querySelector('.modal.device-modal')", timeout=4000)
    s.wait(1400)
    c7 = s.ev("() => ({ connected: NP.providers.state.yandex.connected, error: NP.providers.state.yandex.error || null, token: NP.providers.cfg.yandex.token || null, modal: !!document.querySelector('.device-modal') })")
    print('  cancel:', c7, '| device calls:', len(mock['device_calls']) - n_dev, '| token calls:', len(mock['token_calls']) - n_tok)
    assert not c7['connected'] and c7['token'] is None and c7['error'] is None and not c7['modal'], 'cancel must not connect or error'
    assert len(mock['device_calls']) - n_dev == 1 and len(mock['token_calls']) - n_tok == 0, 'polling continued after cancel'
    assert not any('Не удалось' in t or 'Вход выполнен' in t for t in toasts()), 'unexpected toast after cancel: %r' % toasts()
    s.clear_logs()

    # 7b) expired_token -> retry button -> new code -> success
    mock['poll_script'] = ['expired']
    s.ev("() => { window.__opened = []; document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_selector('.modal.device-modal [data-device-code]', timeout=8000)
    pg.wait_for_function("() => { const m = document.querySelector('.modal.device-modal'); return m && m.querySelector('[data-device-retry]'); }", timeout=6000)
    s.wait(200)
    ex = modal_state()
    print('  expired modal:', {k: ex[k] for k in ('status', 'statusClass', 'retry', 'expiredBox', 'link')})
    assert ex['retry'] and ex['expiredBox'] and ex['link'] is None and 'истёк' in ex['status'].lower(), 'expired state UI wrong: %r' % ex
    assert 'warn' in ex['statusClass'], 'expired status should be warning: %r' % ex['statusClass']
    s.shot('oauth-device-expired')
    s.clear_logs()
    mock['poll_script'] = ['pending', 'ok']
    s.ev("() => { document.querySelector('.modal.device-modal [data-device-retry]').click(); return 1; }")
    pg.wait_for_function("(old) => { const m = document.querySelector('.modal.device-modal'); const c = m && m.querySelector('[data-device-code]'); return !!(c && c.textContent.trim() !== old && !m.querySelector('[data-device-retry]')); }", arg=ex['code'], timeout=8000)
    pg.wait_for_function("() => NP.providers.state.yandex.live && !document.querySelector('.device-modal')", timeout=15000)
    s.wait(300)
    r7 = s.ev("() => { const p = NP.providers, cfg = p.cfg.yandex || {}; return { connected: p.state.yandex.connected, live: p.state.yandex.live, error: p.state.yandex.error || null, token: cfg.token || null, method: cfg.method || null, user: p.state.yandex.user && p.state.yandex.user.name }; }")
    print('  retry after expiry:', r7)
    assert r7['connected'] and r7['live'] and r7['error'] is None and r7['token'] == 'ya-access-token' and r7['method'] == 'device' and r7['user'] == 'Тестер Яндекс', 'retry login failed: %r' % r7
    s.clear_logs()
    clear_toasts()
    s.ev("() => { NP.providers.disconnect('yandex'); return 1; }")
    s.wait(500)
    clear_toasts()
    s.clear_logs()

    # 7c) access_denied -> error state with retry, nothing saved
    mock['poll_script'] = ['denied']
    s.ev("() => { window.__opened = []; document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_selector('.modal.device-modal [data-device-code]', timeout=8000)
    pg.wait_for_function("() => { const m = document.querySelector('.modal.device-modal'); return m && m.querySelector('[data-device-retry]'); }", timeout=6000)
    s.wait(200)
    dn = modal_state()
    print('  denied modal:', {k: dn[k] for k in ('status', 'statusClass', 'retry', 'expiredBox')})
    assert dn['retry'] and 'отклонён' in dn['status'].lower() and 'err' in dn['statusClass'], 'denied state UI wrong: %r' % dn
    s.ev("() => { document.querySelector('.modal.device-modal [data-device-cancel]').click(); return 1; }")
    pg.wait_for_function("() => !document.querySelector('.modal.device-modal')", timeout=4000)
    s.wait(250)
    assert s.ev("() => !NP.providers.state.yandex.connected && !NP.providers.cfg.yandex.token") is True, 'denied flow must not connect'
    s.clear_logs()

    # 7d) unexpected token error -> message with retry
    mock['poll_script'] = ['error']
    s.ev("() => { window.__opened = []; document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_selector('.modal.device-modal [data-device-code]', timeout=8000)
    pg.wait_for_function("() => { const m = document.querySelector('.modal.device-modal'); return m && m.querySelector('[data-device-retry]'); }", timeout=6000)
    s.wait(200)
    er = modal_state()
    print('  error modal:', {k: er[k] for k in ('status', 'statusClass', 'retry')})
    assert er['retry'] and 'Device code revoked' in er['status'] and 'err' in er['statusClass'], 'error state UI wrong: %r' % er
    s.ev("() => { document.querySelector('.modal.device-modal [data-device-cancel]').click(); return 1; }")
    pg.wait_for_function("() => !document.querySelector('.modal.device-modal')", timeout=4000)
    s.wait(250)
    s.clear_logs()

    # 7e) device/code failure -> toast, no modal
    clear_toasts()
    mock['device_start_error'] = True
    s.ev("() => { document.querySelector('#prov-yandex [data-action=\"yandex-login\"]').click(); return 1; }")
    pg.wait_for_function("() => [...document.querySelectorAll('#toasts .toast')].some(t => t.innerText.indexOf('Вход через Яндекс недоступен') >= 0)", timeout=6000)
    st7 = s.ev("() => ({ modal: !!document.querySelector('.device-modal'), toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 160)) })")
    print('  start failure:', st7)
    assert not st7['modal'] and any('Client not found' in t for t in st7['toasts']), 'start failure not reported: %r' % st7
    mock['device_start_error'] = False
    s.clear_logs()
    clear_toasts()

    # 7f) slow_down mapping (direct poll call, no waiting)
    mock['poll_script'] = ['slow_down']
    sl = s.ev("async () => { const r = await NP.providers.yandexDevicePoll({ deviceCode: 'direct' }); return r; }")
    print('  slow_down poll:', sl)
    assert sl == {'status': 'slow_down', 'interval': 1}, 'slow_down not mapped: %r' % sl
    s.clear_logs()

    # 7g) forged callback no longer completes Yandex login
    n_tok_before = len(mock['token_calls'])
    pg.goto(URL + '?code=forged-code&state=wrong-state#/integrations')
    pg.wait_for_selector('#app:not(.booting)', timeout=20000)
    s.wait(900)
    fb = s.ev("() => ({ search: location.search, hash: location.hash, connected: NP.providers.state.yandex.connected, toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 90)) })")
    print('  forged callback:', fb['search'] == '' and fb['hash'] == '#/integrations', '|', fb['toasts'])
    assert fb['search'] == '' and fb['hash'] == '#/integrations' and not fb['connected'], 'forged callback not rejected cleanly'
    assert any('Не удалось завершить вход' in t for t in fb['toasts']), 'generic callback error toast missing'
    assert len(mock['token_calls']) == n_tok_before, 'token endpoint must not be called on forged callback'
    s.clear_logs()
    clear_toasts()

    # 8) manual token fallback works; a non-Music (custom app) token is rejected with a clear error
    n_api2 = len(mock['api_calls'])
    s.ev("() => { const c = document.querySelector('#prov-yandex'); c.querySelector('details.prov-advanced').open = true; c.querySelector('[data-provider-field=\"token\"]').value = 'manual-ya-token'; c.querySelector('[data-action=\"connect-yandex-token\"]').click(); return 1; }")
    pg.wait_for_function("() => NP.providers.state.yandex.live && !document.querySelector('#prov-yandex .is-loading')", timeout=8000)
    s.wait(350)
    f = s.ev("""() => { const p = NP.providers, cfg = p.cfg.yandex || {}, st = p.state.yandex || {}, c = document.querySelector('#prov-yandex');
      return { connected: st.connected, live: st.live, error: st.error || null, token: cfg.token, keys: Object.keys(cfg).sort(), tracks: NP.liveTracks.filter(t => t.provider === 'yandex').length,
               warn: !!c.querySelector('.inline-note.warn'), btn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim() }; }""")
    last_calls = mock['api_calls'][n_api2:]
    print('  manual token fallback:', json.dumps(f, ensure_ascii=False), '| calls:', [urllib.parse.urlparse(c['url']).path for c in last_calls], '| auth:', sorted(set(c['auth'] for c in last_calls)))
    assert last_calls and all(c['auth'] == 'OAuth manual-ya-token' for c in last_calls), 'manual token not sent'
    assert f['connected'] and f['live'] and f['error'] is None and f['token'] == 'manual-ya-token' and f['tracks'] == 1 and not f['warn'], 'manual token connect failed'
    assert f['keys'] == ['connected', 'expiresAt', 'method', 'oauth', 'refreshToken', 'token'] or 'clientId' not in f['keys'], 'clientId should not be saved'
    assert 'Синхронизировать' in f['btn'], 'card not updated after manual connect'
    assert any('Яндекс Музыка подключён' in t for t in toasts()), 'manual connect toast missing: %r' % toasts()
    s.ev("() => { NP.providers.disconnect('yandex'); return 1; }")
    s.wait(450)
    s.clear_logs()
    clear_toasts()
    mock['api_mode'] = 'anon'
    s.ev("() => { const c = document.querySelector('#prov-yandex'); c.querySelector('details.prov-advanced').open = true; c.querySelector('[data-provider-field=\"token\"]').value = 'custom-app-token'; c.querySelector('[data-action=\"connect-yandex-token\"]').click(); return 1; }")
    pg.wait_for_function("() => !!NP.providers.state.yandex.error && !document.querySelector('#prov-yandex .is-loading')", timeout=8000)
    s.wait(350)
    an = s.ev("""() => { const p = NP.providers, c = document.querySelector('#prov-yandex'); return { error: p.state.yandex.error, connected: p.state.yandex.connected, live: p.state.yandex.live, status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(), warn: ((c.querySelector('.inline-note.warn') || {}).innerText || '').trim(), token: p.cfg.yandex.token || null, rec: p.state.yandex.imported || null }; }""")
    print('  anonymous (non-Music) token:', json.dumps({k: an[k] for k in an if k != 'warn'}, ensure_ascii=False))
    print('  toasts:', toasts())
    assert an['error'] and 'не подтвердил вход в Музыку' in an['error'] and an['connected'] and an['live'] is False, 'anonymous account not rejected with clear message: %r' % an
    assert 'Ошибка' in an['status'] and 'не подтвердил' in an['warn'], 'card should show error for anonymous token'
    assert an['rec'] is None, 'nothing should be imported for anonymous token'
    assert any('Не удалось синхронизировать Яндекс Музыка' in t and 'не подтвердил вход' in t for t in toasts()), 'sync error toast missing: %r' % toasts()
    mock['api_mode'] = 'ok'
    s.ev("() => { NP.providers.disconnect('yandex'); return 1; }")
    s.wait(450)
    s.clear_logs()
    clear_toasts()

    for pattern in ('https://oauth.yandex.ru/device/code', 'https://oauth.yandex.ru/token', 'https://api.music.yandex.net/**',
                    'https://storage.mds.yandex.net/**', 'https://strm-test.strm.yandex.net/**', 'https://strm-low.strm.yandex.net/**'):
        pg.unroute(pattern)
    s.dump('oauth')


def scenario_vk(s):
    """VK Музыка: подключение по токену, каталог/поиск/плейлисты, плеер, обновление ссылки и ошибки.

    Сеть api.vk.ru и CDN VK замокана через page.route; живого токена VK в тесте нет.
    """
    print('== vk ==')
    pg = s.pg
    with open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'assets', 'audio', 'aurora-drift.mp3'), 'rb') as _f:
        MP3_BYTES = _f.read()

    def raw_audio(aid, title, url, owner=777, artist='Артист VK'):
        return {
            'id': aid, 'owner_id': owner, 'artist': artist, 'title': title, 'duration': 181,
            'url': url, 'access_key': 'key%d' % aid,
            'thumb': {'photo_270': 'https://sun9.vk.test/%d-270.jpg' % aid, 'photo_600': 'https://sun9.vk.test/%d-600.jpg' % aid},
            'album': {'id': 1, 'owner_id': owner, 'title': 'Альбом VK', 'access_key': 'albkey', 'thumb': {'photo_270': 'https://sun9.vk.test/alb.jpg'}},
        }

    def build_catalog():
        a = {
            101: raw_audio(101, 'Первый трек', 'https://cs1.vk.test/mock/track1.mp3'),
            102: raw_audio(102, 'Закрытый трек', 'https://cs1.vk.test/s/v1/ac/audio_api_unavailable.mp3'),
            103: raw_audio(103, 'Третий трек', 'https://cs1.vk.test/mock/track3.mp3'),
            104: raw_audio(104, 'Четвёртый трек', 'https://cs1.vk.test/mock/track4.mp3'),
            105: raw_audio(105, 'Найденный трек', 'https://cs1.vk.test/mock/track5.mp3'),
        }
        a[101]['url'] = 'https://cs1.vk.test/mock/track1.mp3'
        pl = {'id': 10, 'owner_id': 777, 'type': 'playlist', 'title': 'Мой VK плейлист', 'description': 'Из теста', 'count': 2,
              'photo': {'photo_300': 'https://sun9.vk.test/pl300.jpg'}, 'access_key': 'plkey',
              'original': {'playlist_id': 10, 'owner_id': 777, 'access_key': 'plkey'}}
        return a, pl

    audios, playlist = build_catalog()
    mock = {'calls': [], 'mode': 'ok'}

    def json_route(route, payload, status=200):
        route.fulfill(status=status, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'application/json; charset=utf-8'},
                      body=json.dumps(payload, ensure_ascii=False))

    def on_api(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': '*', 'Access-Control-Allow-Methods': 'GET, OPTIONS'})
            return
        u = urllib.parse.urlparse(req.url)
        qs = urllib.parse.parse_qs(u.query)
        method = u.path.rsplit('/', 1)[-1]
        call = {'method': method, 'v': (qs.get('v') or [''])[0], 'token': (qs.get('access_token') or [''])[0],
                'client_id': (qs.get('client_id') or [''])[0], 'qs': qs, 'url': req.url}
        mock['calls'].append(call)
        mode = mock['mode']
        if mode == 'net':
            route.abort('failed')
            return
        if mode == 'expired':
            json_route(route, {'error': {'error_code': 5, 'error_msg': 'User authorization failed'}}); return
        if mode == 'denied':
            json_route(route, {'error': {'error_code': 15, 'error_msg': 'Access denied'}}); return
        if mode == 'flood':
            json_route(route, {'error': {'error_code': 6, 'error_msg': 'Too many requests per second'}}); return
        if mode == 'captcha':
            json_route(route, {'error': {'error_code': 14, 'error_msg': 'Captcha needed'}}); return
        if method == 'users.get':
            json_route(route, {'response': [{'id': 777, 'first_name': 'Иван', 'last_name': 'Тестов', 'photo_100': 'https://sun9.vk.test/ava.jpg'}]})
        elif method == 'catalog.getAudio':
            json_route(route, {'response': {
                'catalog': {'default_section': 'sec_music', 'sections': [{'id': 'sec_music', 'title': 'Для вас', 'url': ''}, {'id': 'sec_new', 'title': 'Новинки', 'url': ''}]},
                'audios': [audios[101], audios[102]], 'playlists': [playlist],
            }})
        elif method == 'catalog.getSection':
            sid = (qs.get('section_id') or [''])[0]
            if sid == 'sec_music':
                json_route(route, {'response': {'section': {'id': sid, 'title': 'Для вас', 'url': '', 'blocks': [], 'next_from': None}, 'audios': [audios[102], audios[103]], 'playlists': []}})
            elif sid == 'sec_new':
                json_route(route, {'response': {'section': {'id': sid, 'title': 'Новинки', 'url': '', 'blocks': [], 'next_from': None}, 'audios': [audios[104]], 'playlists': []}})
            else:
                json_route(route, {'error': {'error_code': 100, 'error_msg': 'Unknown section'}})
        elif method == 'execute.getPlaylist':
            json_route(route, {'response': {'count': 2, 'items': [audios[101], audios[103]]}})
        elif method == 'audio.get':
            album = (qs.get('album_id') or [''])[0]
            if album == '10':
                json_route(route, {'response': {'count': 2, 'items': [audios[101], audios[103]]}})
            else:
                json_route(route, {'response': {'count': 2, 'items': [audios[101], audios[102]]}})
        elif method == 'audio.getPlaylists':
            json_route(route, {'response': {'count': 1, 'items': [playlist]}})
        elif method == 'audio.search':
            json_route(route, {'response': {'count': 2, 'items': [audios[103], audios[105]]}})
        elif method == 'audio.getById':
            ids = (qs.get('audios') or [''])[0]
            if ids == '777_101':
                fresh = raw_audio(101, 'Первый трек', 'https://cs1.vk.test/mock/track1-refreshed.mp3')
                json_route(route, {'response': [fresh]})
            elif ids == '777_102':
                json_route(route, {'response': [raw_audio(102, 'Закрытый трек', '')]})
            else:
                json_route(route, {'response': []})
        else:
            json_route(route, {'error': {'error_code': 3, 'error_msg': 'Unknown method passed: ' + method}})

    def on_stream(route):
        req = route.request
        if req.method == 'OPTIONS':
            route.fulfill(status=204, headers={'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'range', 'Access-Control-Allow-Methods': 'GET, HEAD, OPTIONS'})
            return
        if mock.get('cdn_410'):
            route.fulfill(status=410, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'text/plain'}, body='gone')
            return
        route.fulfill(status=200, headers={'Access-Control-Allow-Origin': '*', 'Content-Type': 'audio/mpeg', 'Accept-Ranges': 'bytes', 'Content-Length': str(len(MP3_BYTES))}, body=MP3_BYTES)

    pg.route('https://api.vk.ru/method/**', on_api)
    pg.route('https://cs1.vk.test/**', on_stream)

    def clear_toasts():
        s.ev("() => { [...document.querySelectorAll('#toasts .toast')].forEach(t => t.remove()); return 1; }")
    def toast_texts():
        return s.ev("() => [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 200))")

    s.ev("() => { window.__opened = []; window.open = (u) => { window.__opened.push(String(u)); return null; }; return 1; }")

    # 1) Карточка VK Музыки: поля токена и прокси, статус, кнопка подключения
    s.go('#/integrations', 700)
    card = s.ev("""() => {
      const c = document.querySelector('#prov-vk'); if (!c) return null;
      return { name: ((c.querySelector('.prov-title h2') || {}).innerText || '').trim(), status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(),
               token: !!c.querySelector('[data-provider-field="token"]'), proxy: !!c.querySelector('[data-provider-field="proxy"]'),
               tokenType: (c.querySelector('[data-provider-field="token"]') || {}).type,
               btn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim(), steps: c.querySelectorAll('.prov-steps li').length,
               grid: [...document.querySelectorAll('#view .prov-card')].map(x => x.id) };
    }""")
    print('  vk card:', json.dumps(card, ensure_ascii=False))
    assert card and card['name'] == 'VK Музыка' and card['token'] and card['proxy'] and card['tokenType'] == 'password', 'vk card fields missing: %r' % card
    assert 'Не подключено' in card['status'] and 'Подключить' in card['btn'] and card['steps'] >= 3, 'vk card initial state wrong: %r' % card
    assert card['grid'] == ['prov-demo', 'prov-spotify', 'prov-yandex', 'prov-soundcloud', 'prov-vk'], 'provider grid wrong: %r' % card['grid']
    s.ev("() => { document.querySelector('#prov-vk').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(300)
    s.shot('vk-card')
    s.clear_logs()

    # 2) Пустой токен -> подсказка, запросов нет
    s.ev("() => { document.querySelector('#prov-vk [data-action=\"connect-provider\"]').click(); return 1; }")
    s.wait(400)
    t_empty = toast_texts()
    print('  empty token:', t_empty, '| calls:', len(mock['calls']))
    assert any('Укажите токен доступа VK' in t for t in t_empty) and len(mock['calls']) == 0, 'empty vk token should not call API: %r' % t_empty
    clear_toasts()

    # 3) Подключение по ссылке с access_token (vk1.) -> синхронизация каталога, секций и плейлиста
    n0 = len(mock['calls'])
    s.ev("""() => { const i = document.querySelector('#prov-vk [data-provider-field="token"]');
      i.value = 'https://oauth.vk.com/blank.html#access_token=vk1.a.mock-token&expires_in=0&user_id=777'; document.querySelector('#prov-vk [data-action="connect-provider"]').click(); return 1; }""")
    pg.wait_for_function("() => NP.providers.state.vk.live && !document.querySelector('#prov-vk .is-loading')", timeout=12000)
    s.wait(450)
    post = s.ev("""() => {
      const p = NP.providers, cfg = p.cfg.vk || {}, st = p.state.vk, imp = st.imported || {}, c = document.querySelector('#prov-vk');
      return { connected: !!st.connected, live: !!st.live, error: st.error || null, user: st.user && st.user.name, uid: st.user && st.user.id, avatar: st.user && st.user.avatar,
               token: cfg.token || null, keys: Object.keys(cfg).sort(), proxy: cfg.proxy || null,
               tracks: (imp.tracks || []).map(t => ({ id: t.id, title: t.title, artist: t.artist, album: t.album, cover: t.cover, src: t.src, ext: t.externalUrl, prov: t.providerId })),
               playlists: (imp.playlists || []).map(pl => ({ id: pl.id, title: pl.title, ids: pl.trackIds, cover: pl.cover, ext: pl.externalUrl, c1: pl.colors && pl.colors[0] })),
               liveTracks: NP.liveTracks.filter(t => t.provider === 'vk').length,
               cardConnected: c.classList.contains('connected'), status: (c.querySelector('.prov-status').innerText || '').trim(),
               stats: (c.querySelector('.prov-stats') || {}).innerText || '', warn: (c.querySelector('.inline-note.warn') || {}).innerText || '',
               toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 120)) };
    }""")
    print('  connected:', json.dumps({k: post[k] for k in post if k not in ('tracks', 'playlists', 'toasts', 'stats')}, ensure_ascii=False))
    print('  tracks:', json.dumps(post['tracks'], ensure_ascii=False))
    print('  playlists:', json.dumps(post['playlists'], ensure_ascii=False))
    assert post['connected'] and post['live'] and post['error'] is None and post['token'] == 'vk1.a.mock-token' and post['keys'] == ['proxy', 'token'] and not post['proxy'], 'vk config/state wrong: %r' % post
    assert post['user'] == 'Иван Тестов' and post['uid'] == 777 and post['avatar'] == 'https://sun9.vk.test/ava.jpg', 'vk profile wrong: %r' % post
    assert len(post['tracks']) == 4 and post['liveTracks'] == 4, 'vk tracks not imported/deduped: %r' % [t['id'] for t in post['tracks']]
    t101 = [t for t in post['tracks'] if t['id'] == 'vk:777_101'][0]
    assert t101['title'] == 'Первый трек' and t101['artist'] == 'Артист VK' and t101['album'] == 'Альбом VK' and t101['cover'] == 'https://sun9.vk.test/101-600.jpg', 'vk track mapping wrong: %r' % t101
    assert t101['src'] == 'https://cs1.vk.test/mock/track1.mp3' and t101['ext'] == 'https://vk.com/audio?z=audio_777_101' and t101['prov'] == '777_101', 'vk track src/ext wrong: %r' % t101
    t102 = [t for t in post['tracks'] if t['id'] == 'vk:777_102'][0]
    assert t102['src'] is None, 'unavailable track must have no src: %r' % t102
    assert len(post['playlists']) == 1 and post['playlists'][0]['id'] == 'vk:pl:777_10' and post['playlists'][0]['title'] == 'Мой VK плейлист', 'vk playlist mapping wrong: %r' % post['playlists']
    assert post['playlists'][0]['ids'] == ['vk:777_101', 'vk:777_103'] and post['playlists'][0]['cover'] == 'https://sun9.vk.test/pl300.jpg', 'vk playlist tracks/cover wrong: %r' % post['playlists']
    assert post['playlists'][0]['ext'] == 'https://vk.com/music/playlist/777_10' and post['cardConnected'] and 'Иван Тестов' in post['status'] and not post['warn'], 'vk card not re-rendered: %r' % post
    assert any('VK Музыка подключён' in t for t in post['toasts']), 'vk connect toast missing: %r' % post['toasts']
    calls = mock['calls'][n0:]
    seq = [(c['method'], c['v'], c['client_id']) for c in calls]
    print('  api calls:', seq)
    assert seq[0] == ('users.get', '5.131', '6287487'), 'users.get params wrong: %r' % (seq[0],)
    assert seq[1] == ('catalog.getAudio', '5.282', '6287487'), 'catalog.getAudio params wrong: %r' % (seq[1],)
    assert ('catalog.getSection', '5.282', '6287487') in seq and sum(1 for c in seq if c[0] == 'catalog.getSection') == 2, 'catalog sections wrong: %r' % seq
    assert all(c['token'] == 'vk1.a.mock-token' for c in calls), 'access_token not passed'
    cat_sec = [c for c in calls if c['method'] == 'catalog.getSection']
    assert [c['qs'].get('section_id') for c in cat_sec] == [['sec_music'], ['sec_new']], 'default section should go first: %r' % cat_sec
    pl_call = [c for c in calls if c['method'] == 'execute.getPlaylist']
    assert len(pl_call) == 1 and pl_call[0]['qs'].get('id') == ['10'] and pl_call[0]['qs'].get('owner_id') == ['777'] and pl_call[0]['qs'].get('access_key') == ['plkey'], 'execute.getPlaylist params wrong: %r' % pl_call
    assert pl_call[0]['v'] == '5.131' and pl_call[0]['client_id'] == '6287487', 'execute.getPlaylist version/client wrong'
    s.ev("() => { document.querySelector('#prov-vk').scrollIntoView({ block: 'center' }); return 1; }")
    s.wait(300)
    s.shot('vk-connected')
    s.clear_logs()
    clear_toasts()

    # 4) Маппинг ошибок VK API -> понятные сообщения в поиске
    for mode, expect in (('expired', 'Токен VK не подошёл или истёк'), ('denied', 'VK запретил доступ к аудио'), ('flood', 'Слишком много запросов к VK'), ('captcha', 'капче')):
        mock['mode'] = mode
        r = s.ev("async () => { const r = await NP.providers.search('тест', ['vk']); return { n: r.vk.length, err: r.vkError || null }; }")
        print('  api error %s: %r' % (mode, r['err']))
        assert r['n'] == 0 and expect in (r['err'] or ''), 'vk error %s mapped wrong: %r' % (mode, r)
        s.clear_logs()
    mock['mode'] = 'net'
    rnet = s.ev("async () => { const r = await NP.providers.search('тест', ['vk']); return { n: r.vk.length, err: r.vkError || null, shell: !!NP.providers.localShell }; }")
    print('  network/cors error:', rnet)
    assert rnet['n'] == 0 and ('CORS-прокси' in (rnet['err'] or '') or 'связаться с VK API' in (rnet['err'] or '')), 'network error message wrong: %r' % rnet
    if not rnet['shell']:
        assert 'CORS-прокси' in rnet['err'] and 'Novera.exe' in rnet['err'], 'web build should suggest CORS proxy: %r' % rnet
    mock['mode'] = 'ok'
    s.clear_logs()

    # 5) Поиск VK: параметры запроса и разметка треков
    n1 = len(mock['calls'])
    sr = s.ev("async () => { const r = await NP.providers.search('найденный', ['vk']); return { list: r.vk.map(t => ({ id: t.id, title: t.title, src: t.src, cover: t.cover })), err: r.vkError || null }; }")
    print('  search:', json.dumps(sr, ensure_ascii=False))
    sc = [c for c in mock['calls'][n1:] if c['method'] == 'audio.search']
    assert sr['err'] is None and [t['id'] for t in sr['list']] == ['vk:777_103', 'vk:777_105'], 'vk search results wrong: %r' % sr
    assert len(sc) == 1 and sc[0]['qs'].get('q') == ['найденный'] and sc[0]['qs'].get('count') == ['30'] and sc[0]['v'] == '5.131' and sc[0]['client_id'] == '6287487', 'audio.search params wrong: %r' % sc
    s.clear_logs()

    # 6) Воспроизведение трека VK в плеере Novera
    play = s.ev("""() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101'); return { can: NP.providers.canPlay(t), title: t.title }; }""")
    print('  play vk track:', play)
    assert play['can'] is True and play['title'] == 'Первый трек'
    s.ev("() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101'); NP.player.playContext([t], 0); return 1; }")
    pg.wait_for_function("() => NP.player.state.playing && NP.audio.activeDeck().el.currentTime > 0.35", timeout=15000)
    st = s.ev("""() => { const t = NP.player.current(), d = NP.audio.activeDeck(), el = d.el;
      return { id: t.id, src: t.src, playing: NP.player.state.playing, paused: el.paused, time: el.currentTime, ready: el.readyState, pbTitle: document.querySelector('#pb-title').innerText, chip: (document.querySelector('.np-track-src, #pb .src-chip') || {}).innerText || '' }; }""")
    print('  vk playback:', json.dumps(st, ensure_ascii=False))
    assert st['id'] == 'vk:777_101' and st['src'] == 'https://cs1.vk.test/mock/track1.mp3' and st['playing'] and not st['paused'] and st['time'] > 0.35 and st['ready'] >= 2, 'vk track did not play: %r' % st
    assert 'Первый трек' in st['pbTitle'], 'player bar should show vk track: %r' % st['pbTitle']
    s.pg.evaluate("() => { NP.audio.pause(); return 1; }")
    s.wait(250)
    s.clear_logs()
    clear_toasts()

    # 7) Обновление временной ссылки через audio.getById
    n2 = len(mock['calls'])
    rf = s.ev("""async () => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101'); t._streamAt = 0; t._streamUrl = null; t.src = null;
      const u = await NP.providers.resolveStream(t); return { u, src: t.src, at: t._streamAt > 0 }; }""")
    print('  refresh stream:', rf)
    rc = mock['calls'][n2:]
    assert rf['u'] == 'https://cs1.vk.test/mock/track1-refreshed.mp3' and rf['src'] == rf['u'] and rf['at'], 'vk stream was not refreshed: %r' % rf
    assert len(rc) == 1 and rc[0]['method'] == 'audio.getById' and rc[0]['qs'].get('audios') == ['777_101'] and rc[0]['v'] == '5.131' and rc[0]['client_id'] == '6287487', 'audio.getById params wrong: %r' % rc
    s.clear_logs()

    # 8) Недоступный трек (пустой url / audio_api_unavailable) -> «VK не отдал поток» + «Открыть»
    s.ev("() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_102'); NP.player.playContext([t], 0); return { can: NP.providers.canPlay(t) }; }")
    pg.wait_for_function("() => [...document.querySelectorAll('#toasts .toast')].some(t => t.innerText.indexOf('VK не отдал поток') >= 0)", timeout=8000)
    s.wait(250)
    no = s.ev("""() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_102');
      return { can: NP.providers.canPlay(t), playing: NP.player.state.playing, src: t.src || null,
               toasts: [...document.querySelectorAll('#toasts .toast')].map(x => ({ text: x.innerText.replace(/\\n/g, ' | ').slice(0, 200), btn: !!x.querySelector('.toast-action') })) }; }""")
    print('  unavailable track:', json.dumps(no, ensure_ascii=False))
    assert no['playing'] is False and no['src'] is None, 'unavailable vk track must not play: %r' % no
    assert any('VK не отдал поток' in t['text'] and 'Открыть' in t['text'] and t['btn'] for t in no['toasts']), 'vk toast wrong: %r' % no['toasts']
    s.ev("() => { const b = [...document.querySelectorAll('#toasts .toast')].find(t => t.innerText.indexOf('VK не отдал поток') >= 0); const a = b && b.querySelector('.toast-action'); if (a) a.click(); return !!a; }")
    s.wait(350)
    opened = s.ev("() => (window.__opened || []).slice(-1)[0] || null")
    print('  open external:', opened)
    assert opened == 'https://vk.com/audio?z=audio_777_102', 'vk external fallback url wrong: %r' % opened
    s.shot('vk-unplayable')
    s.clear_logs()
    clear_toasts()

    # 9) Ошибка синхронизации по кнопке (токен истёк) -> карточка показывает причину
    mock['mode'] = 'expired'
    s.go('#/integrations', 600)
    s.ev("() => { document.querySelector('#prov-vk [data-action=\"sync-provider\"]').click(); return 1; }")
    pg.wait_for_function("() => { const e = NP.providers.state.vk.error || ''; return e.indexOf('Токен VK') >= 0 && !document.querySelector('#prov-vk .is-loading'); }", timeout=8000)
    s.wait(350)
    err = s.ev("""() => { const c = document.querySelector('#prov-vk'), st = NP.providers.state.vk;
      return { error: st.error, connected: !!st.connected, live: !!st.live, warn: ((c.querySelector('.inline-note.warn') || {}).innerText || '').trim(),
               status: ((c.querySelector('.prov-status') || {}).innerText || '').trim(), syncBtn: ((c.querySelector('.prov-actions .btn.primary') || {}).innerText || '').trim(),
               toasts: [...document.querySelectorAll('#toasts .toast')].map(t => t.innerText.replace(/\\n/g, ' | ').slice(0, 140)) }; }""")
    print('  sync error:', json.dumps({k: err[k] for k in err if k != 'toasts'}, ensure_ascii=False), '| toasts:', err['toasts'])
    assert err['connected'] and not err['live'] and 'Токен VK не подошёл или истёк' in (err['error'] or ''), 'vk sync error state wrong: %r' % err
    assert 'Токен VK' in err['warn'] and 'Синхронизировать' in err['syncBtn'], 'vk card should show error note: %r' % err
    assert any('Не удалось синхронизировать VK Музыка' in t for t in err['toasts']), 'vk sync error toast missing: %r' % err['toasts']
    mock['mode'] = 'ok'
    clear_toasts()
    s.ev("() => { document.querySelector('#prov-vk [data-action=\"sync-provider\"]').click(); return 1; }")
    pg.wait_for_function("() => NP.providers.state.vk.live && !document.querySelector('#prov-vk .is-loading')", timeout=10000)
    s.wait(250)
    assert s.ev("() => !(NP.providers.state.vk.error) && NP.liveTracks.filter(t => t.provider === 'vk').length === 4"), 'vk sync should recover'
    s.clear_logs()
    clear_toasts()

    # 10) Прокси: разбор адреса и сохранение при отключении
    px = s.ev("""() => { const P = NP.providers; P.save('vk', { proxy: 'https://p.test/?url={url}' });
      const a = P.vkProxyUrl('https://api.vk.ru/method/users.get?v=5.131&a=1'); P.save('vk', { proxy: 'https://p.test/proxy' });
      const b = P.vkProxyUrl('https://api.vk.ru/method/users.get?a=1'); P.save('vk', { proxy: 'https://p.test/api?key=1' });
      const c = P.vkProxyUrl('https://api.vk.ru/method/users.get?a=1'); P.save('vk', { proxy: '' });
      const d = P.vkProxyUrl('https://api.vk.ru/method/users.get?a=1'); return { a, b, c, d }; }""")
    print('  proxy url formats:', {k: v[:64] for k, v in px.items()})
    assert px['a'] == 'https://p.test/?url=' + urllib.parse.quote('https://api.vk.ru/method/users.get?v=5.131&a=1', safe=''), 'vk proxy {url} format wrong: %r' % px['a']
    assert px['b'] == 'https://p.test/proxy/' + urllib.parse.quote('https://api.vk.ru/method/users.get?a=1', safe=''), 'vk proxy prefix format wrong: %r' % px['b']
    assert px['c'] == 'https://p.test/api?key=1=' + urllib.parse.quote('https://api.vk.ru/method/users.get?a=1', safe=''), 'vk proxy query format wrong: %r' % px['c']
    assert px['d'] == 'https://api.vk.ru/method/users.get?a=1', 'vk direct url wrong: %r' % px['d']

    s.ev("() => { NP.providers.save('vk', { proxy: 'https://proxy.example/' }); NP.providers.disconnect('vk'); return 1; }")
    s.wait(450)
    disc = s.ev("""() => { const p = NP.providers, cfg = p.cfg.vk || {}, st = p.state.vk, c = document.querySelector('#prov-vk');
      return { cfg: cfg, connected: !!st.connected, imported: st.imported || null, live: NP.liveTracks.filter(t => t.provider === 'vk').length,
               status: c ? ((c.querySelector('.prov-status') || {}).innerText || '').trim() : '', stored: localStorage.getItem('novera.provider.vk') }; }""")
    print('  after disconnect:', disc)
    assert disc['cfg'] == {'proxy': 'https://proxy.example/'} and not disc['connected'] and disc['imported'] is None and disc['live'] == 0, 'vk disconnect should keep proxy only: %r' % disc
    s.clear_logs()
    clear_toasts()

    # 11) Устаревший токен (не vk1.): audio.get / audio.getPlaylists / audio.get(album_id), без client_id
    n3 = len(mock['calls'])
    s.ev("""() => { const c = document.querySelector('#prov-vk');
      c.querySelector('[data-provider-field="token"]').value = 'legacy-token-123';
      c.querySelector('[data-provider-field="proxy"]').value = '';
      c.querySelector('[data-action="connect-provider"]').click(); return 1; }""")
    pg.wait_for_function("() => NP.providers.state.vk.live && !document.querySelector('#prov-vk .is-loading')", timeout=12000)
    s.wait(350)
    leg = s.ev("""() => { const p = NP.providers, cfg = p.cfg.vk || {}, st = p.state.vk, imp = st.imported || {};
      return { token: cfg.token, keys: Object.keys(cfg).sort(), live: !!st.live, error: st.error || null,
               tracks: (imp.tracks || []).map(t => t.id), playlists: (imp.playlists || []).map(pl => pl.id + ':' + pl.trackIds.join('+')),
               tokenField: document.querySelector('#prov-vk [data-provider-field="token"]').value }; }""")
    print('  legacy token sync:', json.dumps(leg, ensure_ascii=False))
    lc = mock['calls'][n3:]
    lseq = [(c['method'], c['v'], c['client_id'], (c['qs'].get('album_id') or [''])[0]) for c in lc]
    print('  legacy calls:', lseq)
    assert leg['live'] and leg['error'] is None and leg['token'] == 'legacy-token-123' and leg['keys'] == ['proxy', 'token'], 'legacy vk token not saved: %r' % leg
    assert leg['tracks'] == ['vk:777_101', 'vk:777_103', 'vk:777_102'] or set(leg['tracks']) == {'vk:777_101', 'vk:777_102', 'vk:777_103'}, 'legacy vk tracks wrong: %r' % leg['tracks']
    assert leg['playlists'] == ['vk:pl:777_10:vk:777_101+vk:777_103'], 'legacy vk playlist tracks wrong: %r' % leg['playlists']
    assert all(c['client_id'] == '' for c in lc), 'legacy token must not send client_id: %r' % lseq
    assert all(c['v'] == '5.131' and c['token'] == 'legacy-token-123' for c in lc), 'legacy token params wrong: %r' % lseq
    lmethods = [c[0] for c in lseq]
    assert lmethods[0] == 'users.get' and 'execute.getPlaylist' not in lmethods and 'catalog.getAudio' not in lmethods, 'legacy token must use audio.* methods: %r' % lseq
    assert lmethods.count('audio.get') == 2 and lmethods.count('audio.getPlaylists') == 1, 'legacy vk API sequence wrong: %r' % lseq
    assert any(c[0] == 'audio.get' and c[3] == '10' for c in lseq), 'legacy playlist tracks should use audio.get with album_id: %r' % lseq
    s.clear_logs()

    # 12) Ошибка воспроизведения (410) сбрасывает ссылку VK и помечает _vkFailed
    clear_toasts()
    mock['cdn_410'] = True
    s.ev("() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101'); t._streamAt = 0; t._streamUrl = null; t.src = null; t._vkFailed = false; NP.player.playContext([t], 0); return 1; }")
    pg.wait_for_function("() => !NP.player.state.playing && !!NP.audio.activeDeck().el.error", timeout=10000)
    s.wait(400)
    st410 = s.ev("""() => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101');
      return { src: t.src || null, stream: t._streamUrl || null, at: t._streamAt || 0, failed: !!t._vkFailed,
               toasts: [...document.querySelectorAll('#toasts .toast')].map(x => x.innerText.replace(/\\n/g, ' | ').slice(0, 160)) }; }""")
    print('  cdn 410:', st410)
    assert st410['src'] is None and st410['stream'] is None and st410['at'] == 0 and st410['failed'], 'stale vk stream not invalidated: %r' % st410
    assert any('Ошибка воспроизведения' in t for t in st410['toasts']), 'audio error toast missing: %r' % st410['toasts']
    mock['cdn_410'] = False
    n5 = len(mock['calls'])
    s.clear_logs()
    clear_toasts()
    retry = s.ev("""async () => { const t = NP.liveTracks.find(x => x.id === 'vk:777_101');
      const u = await NP.providers.resolveStream(t); return { u, src: t.src || null, failed: !!t._vkFailed, at: t._streamAt > 0 }; }""")
    print('  retry after 410:', retry, '| calls:', [c['method'] for c in mock['calls'][n5:]])
    assert retry['u'] == 'https://cs1.vk.test/mock/track1-refreshed.mp3' and retry['src'] == retry['u'] and retry['failed'] is False, 'vk stream did not recover: %r' % retry
    assert [c['method'] for c in mock['calls'][n5:]] == ['audio.getById'], 'refresh after error should call audio.getById'
    s.ev("() => { NP.audio.pause(); return 1; }")
    s.clear_logs()
    clear_toasts()

    # 13) Отключаем VK и убираем моки
    s.ev("() => { NP.providers.disconnect('vk'); return 1; }")
    s.wait(350)
    s.clear_logs()
    for pattern in ('https://api.vk.ru/method/**', 'https://cs1.vk.test/**'):
        pg.unroute(pattern)
    s.dump('vk')


def main():
    which = sys.argv[1:] or ['all']
    if 'all' in which:
        which = ['views', 'playback', 'drawers', 'modals', 'themes', 'misc', 'flows', 'oauth', 'vk']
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
                   'modals': scenario_modals, 'themes': scenario_themes, 'misc': scenario_misc, 'flows': scenario_flows, 'oauth': scenario_oauth, 'vk': scenario_vk}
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
