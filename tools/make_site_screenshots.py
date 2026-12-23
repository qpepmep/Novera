# -*- coding: utf-8 -*-
"""Пересъёмка скриншотов для сайта (docs/site/assets/app-*.jpg|webp).

Поднимает локальную страницу (tools/serve.py docs <port>), подставляет
демонстрационные данные в localStorage и снимает 6 экранов 1280x800,
после чего сохраняет JPG/WebP 1280x800.
"""
import base64
import io
import json
import math
import os
import struct
import subprocess
import sys
import time
import urllib.parse

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(ROOT, 'docs')
OUT = os.path.join(DOCS, 'site', 'assets')
PORT = 4179
URL = 'http://127.0.0.1:%d/' % PORT


def cover(c1, c2, label):
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400" viewBox="0 0 400 400">'
        '<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="%s"/><stop offset="1" stop-color="%s"/></linearGradient></defs>'
        '<rect width="400" height="400" fill="url(#g)"/>'
        '<circle cx="300" cy="90" r="150" fill="#ffffff" opacity=".08"/>'
        '<circle cx="80" cy="330" r="190" fill="#000000" opacity=".18"/>'
        '<path d="M0 300 Q120 240 220 290 T400 270 V400 H0Z" fill="#ffffff" opacity=".07"/>'
        '<text x="32" y="352" font-family="Segoe UI, Arial, sans-serif" font-size="34" font-weight="700" fill="#ffffff" fill-opacity=".88">%s</text>'
        '</svg>' % (c1, c2, label)
    )
    return 'data:image/svg+xml;charset=utf-8,' + urllib.parse.quote(svg)


def demo_wav(seconds=45, sr=8000):
    n = int(seconds * sr)
    frames = bytearray()
    for i in range(n):
        v = int(4200 * math.sin(2 * math.pi * 220 * i / sr) + 1800 * math.sin(2 * math.pi * 330 * i / sr))
        frames += struct.pack('<h', v)
    data = bytes(frames)
    hdr = b'RIFF' + struct.pack('<I', 36 + len(data)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 1, sr, sr * 2, 2, 16) + b'data' + struct.pack('<I', len(data))
    return 'data:audio/wav;base64,' + base64.b64encode(hdr + data).decode('ascii')


def build_store():
    def track(pid, provider, title, artist, album, dur, c1, c2, mono):
        return {'id': '%s:%s' % (provider, pid), 'provider': provider, 'providerId': str(pid), 'title': title, 'artist': artist,
                'album': album, 'cover': cover(c1, c2, mono), 'duration': dur, 'src': None, 'externalUrl': None,
                'year': 2026, 'colors': [c1, c2], 'playable': True}

    y = [
        track('140649364', 'yandex', 'Тихий вечер', 'Тихий берег', 'Вечерние огни', 225, '#2a3f7a', '#0c1428', 'ТВ'),
        track('145607859', 'yandex', 'Северный ветер', 'Полярный круг', 'Белые ночи', 198, '#1f6f6b', '#0a2422', 'СВ'),
        track('143821827', 'yandex', 'Медленные волны', 'Тихий берег', 'Вечерние огни', 241, '#8a5a2b', '#2a1808', 'МВ'),
        track('140132291', 'yandex', 'Первый снег', 'Зимний сад', 'Декабрь', 187, '#54488f', '#1a1533', 'ПС'),
    ]
    v = [
        track('683615553_456239663', 'vk', 'Дорога домой', 'Тихий берег', 'Поздний поезд', 212, '#8f3f5a', '#2c101b', 'ДД'),
        track('683615553_456239664', 'vk', 'Городские огни', 'Северный проспект', 'Ночная смена', 204, '#1f5f8f', '#0a1f30', 'ГО'),
        track('683615553_456239665', 'vk', 'Плеер в кармане', 'Летний двор', 'Кассета', 176, '#8a6a24', '#2c1f08', 'ПК'),
        track('683615553_456239666', 'vk', 'Тёплый асфальт', 'Летний двор', 'Кассета', 193, '#2f7a3f', '#0d2613', 'ТА'),
    ]
    s = [
        track('sp-demo-1', 'spotify', 'Ночной эфир', 'Тихий берег', 'Радиоволна', 208, '#1f6f4a', '#0a2417', 'НЭ'),
        track('sp-demo-2', 'spotify', 'Тихий рассвет', 'Зимний сад', 'Декабрь', 231, '#8f4f2c', '#2c150a', 'ТР'),
    ]
    store = {}
    store['tishora.provider.yandex'] = {'token': 'demo-yandex-token', 'method': 'device'}
    store['tishora.provider.yandex.imported'] = {
        'user': {'name': 'Анна Петрова', 'login': 'anna.petrova', 'id': '42'},
        'tracks': y, 'playlists': [{
            'id': 'yandex:pl:1001', 'provider': 'yandex', 'title': 'Вечерний плейлист', 'description': '',
            'trackIds': [t['id'] for t in y] + [v[0]['id']], 'colors': ['#FFCC00', '#6b5300'], 'cover': None, 'externalUrl': None,
        }], 'live': True,
    }
    store['tishora.provider.yandex.synced'] = 1797960000000
    store['tishora.provider.vk'] = {'token': 'vk1.a.demo-token'}
    store['tishora.provider.vk.imported'] = {
        'user': {'name': 'Анна Петрова', 'id': 777, 'avatar': cover('#2a3f7a', '#0c1428', 'АП')},
        'tracks': v, 'playlists': [{
            'id': 'vk:pl:777_10', 'provider': 'vk', 'title': 'Дорога домой', 'description': 'Долгая дорога',
            'trackIds': [t['id'] for t in v], 'colors': ['#7aa7f0', '#1b2740'], 'cover': None, 'externalUrl': None,
        }], 'live': True,
    }
    store['tishora.provider.vk.synced'] = 1797960000000
    store['tishora.provider.spotify'] = {'accessToken': 'demo-spotify-token', 'clientId': 'demo-client', 'expiresAt': 4102444800000}
    store['tishora.provider.spotify.imported'] = {
        'user': {'name': 'Анна Петрова'}, 'tracks': s, 'playlists': [{
            'id': 'spotify:pl:demo', 'provider': 'spotify', 'title': 'Фокус', 'description': '',
            'trackIds': [t['id'] for t in s], 'colors': ['#73c08c', '#14301b'], 'cover': None, 'externalUrl': None,
        }], 'live': True,
    }
    store['tishora.provider.spotify.synced'] = 1797960000000
    store['tishora.state'] = {
        'shuffle': False, 'repeat': 'off', 'volume': 0.72, 'muted': False, 'speed': 1, 'crossfade': 0,
        'liked': [y[0]['id'], y[2]['id'], v[0]['id'], s[0]['id']],
        'userPlaylists': [],
        'history': [{'id': v[0]['id'], 'ts': 1797960000000}, {'id': y[0]['id'], 'ts': 1797959000000}, {'id': y[1]['id'], 'ts': 1797958000000}],
        'eq': [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 'eqEnabled': False,
        'theme': 'aurora', 'visualizer': 'columns', 'visualizerV': 2, 'bgAnim': True, 'reduceMotion': False,
        'queueIds': [y[0]['id'], y[1]['id'], y[2]['id'], y[3]['id'], v[0]['id'], v[1]['id'], v[2]['id'], v[3]['id']],
        'index': 0, 'context': None,
    }
    return store


def save_shot(png, name):
    im = Image.open(io.BytesIO(png)).convert('RGB')
    if im.size != (1280, 800):
        im = im.resize((1280, 800), Image.LANCZOS)
    jpg = os.path.join(OUT, name + '.jpg')
    webp = os.path.join(OUT, name + '.webp')
    im.save(jpg, 'JPEG', quality=84, optimize=True, progressive=True)
    im.save(webp, 'WEBP', quality=82, method=6)
    print('  saved %s.jpg (%d KB), .webp (%d KB)' % (name, os.path.getsize(jpg) // 1024, os.path.getsize(webp) // 1024))


INIT_SCRIPT = """(data) => {
    if (location.origin !== data.origin) return;
    try { localStorage.clear(); } catch (e) {}
    const store = data.store;
    const imp = store['tishora.provider.yandex.imported'];
    if (imp && imp.tracks && imp.tracks[0]) imp.tracks[0].src = data.wav;
    Object.keys(store).forEach((k) => localStorage.setItem(k, JSON.stringify(store[k])));
}"""


def main():
    srv = subprocess.Popen([sys.executable, '-X', 'utf8', os.path.join(ROOT, 'tools', 'serve.py'), DOCS, str(PORT)],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        time.sleep(1.2)
        data = {'origin': URL.rstrip('/'), 'store': build_store(), 'wav': demo_wav()}
        with sync_playwright() as p:
            browser = p.chromium.launch(channel='chrome', headless=True, args=['--autoplay-policy=no-user-gesture-required', '--mute-audio'])

            # 1) Экран подключения — без сохранённых сервисов.
            ctx = browser.new_context(viewport={'width': 1280, 'height': 800}, device_scale_factor=1)
            pg = ctx.new_page()
            pg.goto(URL + '#/home', wait_until='load')
            pg.wait_for_timeout(1000)
            save_shot(pg.screenshot(), 'app-gate')
            ctx.close()

            # 2) Основные экраны с демо-библиотекой.
            ctx = browser.new_context(viewport={'width': 1280, 'height': 800}, device_scale_factor=1)
            ctx.add_init_script('(%s)(%s)' % (INIT_SCRIPT, json.dumps(data, ensure_ascii=False)))
            pg = ctx.new_page()
            pg.goto(URL + '#/home', wait_until='load')
            pg.wait_for_selector('#app:not(.booting)', timeout=20000)
            pg.wait_for_timeout(1000)

            # Запускаем первый трек и отматываем на 8 секунд.
            pg.evaluate("(wav) => { (NP.liveTracks || []).forEach((t) => { if (t.provider !== 'spotify') t.src = wav; }); return 1; }", data['wav'])
            pg.evaluate("() => { NP.player.toggle(); return 1; }")
            pg.wait_for_timeout(800)
            pg.evaluate("() => { NP.player.seek(8); document.querySelector('#toasts').innerHTML = ''; return 1; }")
            pg.wait_for_timeout(900)
            pg.evaluate("() => { document.querySelector('#toasts').innerHTML = ''; return 1; }")
            save_shot(pg.screenshot(), 'app-main')

            # 3) «Сейчас играет».
            pg.evaluate("() => { NP.ui.openNowPlaying(); return 1; }")
            pg.wait_for_timeout(900)
            save_shot(pg.screenshot(), 'app-now')
            pg.keyboard.press('Escape')
            pg.wait_for_timeout(500)

            # 4) «Сервисы и интеграции».
            pg.evaluate("() => { location.hash = '#/integrations'; return 1; }")
            pg.wait_for_timeout(1000)
            pg.evaluate("() => { document.querySelector('#toasts').innerHTML = ''; return 1; }")
            save_shot(pg.screenshot(), 'app-integrations')

            # 5) Светлая тема Minimal на главной.
            pg.evaluate("() => { NP.player.setTheme('minimal'); location.hash = '#/home'; return 1; }")
            pg.wait_for_timeout(900)
            pg.evaluate("() => { document.querySelector('#toasts').innerHTML = ''; return 1; }")
            save_shot(pg.screenshot(), 'app-light')

            # 6) «Что нового» — текущая версия 0.1.3.
            pg.evaluate("() => { NP.player.setTheme('aurora'); location.hash = '#/versions'; return 1; }")
            pg.wait_for_timeout(1000)
            pg.evaluate("() => { document.querySelector('#toasts').innerHTML = ''; return 1; }")
            save_shot(pg.screenshot(), 'app-versions')
            ctx.close()
            browser.close()
    finally:
        srv.terminate()


if __name__ == '__main__':
    main()
