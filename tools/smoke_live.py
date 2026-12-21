# -*- coding: utf-8 -*-
"""Проверка опубликованной веб-версии Novera (GitHub Pages) в headless Chrome.

Использование:  python tools/smoke_live.py [url]
По умолчанию проверяется https://qpepmep.github.io/Novera/.
"""
import json
import os
import sys

from playwright.sync_api import sync_playwright

URL = (sys.argv[1] if len(sys.argv) > 1 else 'https://qpepmep.github.io/Novera/').rstrip('/') + '/'


def main():
    errors, warnings = [], []
    with sync_playwright() as p:
        browser = p.chromium.launch(channel='chrome', headless=True, args=[
            '--autoplay-policy=no-user-gesture-required', '--mute-audio'])
        ctx = browser.new_context(viewport={'width': 1440, 'height': 900}, device_scale_factor=1)
        pg = ctx.new_page()
        pg.on('console', lambda m: errors.append(m.text) if m.type == 'error' else (warnings.append(m.text) if m.type == 'warning' else None))
        pg.on('pageerror', lambda e: errors.append('PAGEERROR: ' + str(e)))
        pg.on('response', lambda r: warnings.append('HTTP %d: %s' % (r.status, r.url)) if r.status >= 400 else None)
        pg.goto(URL + '#/home', wait_until='domcontentloaded', timeout=60000)
        pg.wait_for_selector('#app:not(.booting)', timeout=45000)
        pg.wait_for_timeout(2000)
        info = pg.evaluate("""() => ({
            url: location.href, protocol: location.protocol, title: document.title, theme: document.documentElement.dataset.theme,
            tracks: NP.TRACKS.length,
            localShell: !!NP.providers.localShell, redirectUri: NP.providers.redirectUri(),
            yandexUrl: NP.providers.yandexUrl('/account/status'),
            audioBase: NP.audio && NP.audio.base ? NP.audio.base : null
        })""")
        print('info:', json.dumps(info, ensure_ascii=False))
        assert info['protocol'] == 'https:', 'not https'
        assert info['redirectUri'] == URL, 'redirectUri %r != %r' % (info['redirectUri'], URL)
        assert not info['localShell'], 'web version must not detect desktop shell'
        assert info['yandexUrl'].startswith('https://api.music.yandex.net/'), 'web yandex url should be direct by default: %r' % info['yandexUrl']

        # интеграции: карточка Яндекса
        pg.evaluate("() => { location.hash = '#/integrations'; return 1; }")
        pg.wait_for_timeout(900)
        card = pg.evaluate("""() => {
            const c = document.querySelector('#prov-yandex');
            if (!c) return null;
            return {
                login: !!c.querySelector('[data-action="yandex-login"]'),
                client: !!c.querySelector('[data-provider-field="clientId"]'),
                readonly: !!c.querySelector('.field.readonly'),
                hint: ((c.querySelector('.oauth-head small') || {}).innerText || '').trim(),
                tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim(),
                link: (c.querySelector('.prov-actions a[href="https://ya.ru/device"]') || {}).href || '',
                proxy: !!c.querySelector('[data-provider-field="proxy"]'),
                fallback: !!c.querySelector('details.prov-advanced'),
                oldApi: typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined',
            };
        }""")
        print('yandex card:', json.dumps(card, ensure_ascii=False))
        assert card and card['login'] and card['fallback'] and card['proxy'], 'yandex card incomplete: %r' % (card,)
        assert not card['client'] and not card['readonly'] and not card['oldApi'], 'legacy Yandex PKCE UI still live: %r' % (card,)
        assert 'код' in card['hint'].lower() and 'ya.ru/device' in card['hint'].lower() and card['link'] == 'https://ya.ru/device', 'device-flow hint missing on live site: %r' % (card,)
        assert 'код' in card['tag'].lower() and 'pkce' not in card['tag'].lower(), 'device-flow tag missing on live site: %r' % (card,)

        # воспроизведение и перемотка (Range-запросы к GitHub Pages)
        pg.evaluate("() => { location.hash = '#/home'; return 1; }")
        pg.wait_for_timeout(800)
        pg.click('.track-row[data-track-id]')
        pg.wait_for_timeout(2600)
        pl = pg.evaluate("""() => { const el = NP.audio.activeDeck().el; const s = NP.audio.activeDeck().src || (NP.audio.activeDeck().state && NP.audio.activeDeck().state.src) || ''; return { playing: NP.player.state.playing, paused: el.paused, t: el.currentTime, dur: el.duration, ready: el.readyState, title: NP.player.state.track && NP.player.state.track.title, app: document.querySelector('#app').className }; }""")
        print('playing:', json.dumps(pl, ensure_ascii=False))
        assert pl['playing'] and not pl['paused'] and pl['t'] > 0.5 and pl['ready'] >= 3, 'audio did not play on live site: %r' % (pl,)
        pg.evaluate("() => { NP.player.seek(60); return 1; }")
        pg.wait_for_timeout(1600)
        sk = pg.evaluate("() => { const el = NP.audio.activeDeck().el; return { t: el.currentTime, paused: el.paused, cur: document.querySelector('#pb-time-cur').innerText }; }")
        print('after seek(60):', json.dumps(sk, ensure_ascii=False))
        assert abs(sk['t'] - 60) < 5 and not sk['paused'], 'seek failed on live site: %r' % (sk,)
        pg.evaluate("() => { NP.audio.pause(); return 1; }")

        # перезагрузка с ?code=...&state=... не должна ломать сайт (чужой/просроченный state)
        pg.goto(URL + '?code=forged&state=wrong#/integrations', wait_until='domcontentloaded', timeout=60000)
        pg.wait_for_selector('#app:not(.booting)', timeout=45000)
        pg.wait_for_timeout(2000)
        after = pg.evaluate("() => ({ search: location.search, storedOauth: !!(JSON.parse(localStorage.getItem('novera.v1') || '{}').yandex || {}).pkce, cls: document.querySelector('#app').className })")
        print('after forged callback:', json.dumps(after, ensure_ascii=False))
        assert after['search'] == '', 'callback query was not cleaned from the URL'

        print('console errors:', json.dumps(errors, ensure_ascii=False))
        print('console warnings:', json.dumps(warnings[:10], ensure_ascii=False))
        browser.close()
    if errors or warnings:
        raise SystemExit('live smoke: console issues')
    print('LIVE SMOKE OK')


if __name__ == '__main__':
    main()
