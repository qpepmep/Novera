# -*- coding: utf-8 -*-
"""Проверка опубликованной Tishora 2.0.x (GitHub Pages + лендинг + exe) в headless Chrome.

Использование:  python -X utf8 tools/smoke_live.py [url]
По умолчанию проверяется https://qpepmep.github.io/Tishora/.
"""
import json
import sys
import urllib.request

from playwright.sync_api import sync_playwright

URL = (sys.argv[1] if len(sys.argv) > 1 else 'https://qpepmep.github.io/Tishora/').rstrip('/') + '/'
SITE = URL + 'site/'
EXE = 'https://github.com/qpepmep/Tishora/releases/latest/download/Tishora.exe'


def head_size(url):
    req = urllib.request.Request(url, method='HEAD', headers={'User-Agent': 'TishoraSmoke/1.1'})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.status, r.geturl(), int(r.headers.get('Content-Length') or 0)


def main():
    errors, warnings = [], []
    with sync_playwright() as p:
        browser = p.chromium.launch(channel='chrome', headless=True, args=['--mute-audio'])
        ctx = browser.new_context(viewport={'width': 1440, 'height': 900}, device_scale_factor=1)
        pg = ctx.new_page()
        pg.on('console', lambda m: errors.append(m.text) if m.type == 'error' else (warnings.append(m.text) if m.type == 'warning' else None))
        pg.on('pageerror', lambda e: errors.append('PAGEERROR: ' + str(e)))
        pg.on('response', lambda r: warnings.append('HTTP %d: %s' % (r.status, r.url)) if r.status >= 400 else None)

        pg.goto(URL + '#/home', wait_until='domcontentloaded', timeout=60000)
        pg.wait_for_selector('#app:not(.booting)', timeout=45000)
        pg.wait_for_timeout(1800)

        # 1. Экран подключения и отсутствие демо-музыки.
        gate = pg.evaluate("""() => ({
            protocol: location.protocol, version: NP.APP_VERSION, localShell: !!NP.providers.localShell, redirectUri: NP.providers.redirectUri(),
            hidden: document.querySelector('#gate').hidden, gated: !!NP.ui.gated,
            cards: [...document.querySelectorAll('#gate-list .gate-card')].map(c => c.dataset.gate),
            tracks: NP.allTracks().length, demoMeta: Object.keys(NP.PROVIDERS_META),
            dl: (() => { const a = document.querySelector('#topbar-download'); return a && a.offsetParent ? { href: a.href, text: a.innerText.replace(/\\s+/g, ' ').trim() } : null; })(),
            titlebar: (() => { const t = document.querySelector('#titlebar'); return !!(t && t.offsetParent); })(),
            themes: NP.THEMES.length,
        })""")
        print('gate:', json.dumps(gate, ensure_ascii=False))
        assert gate['protocol'] == 'https:', 'not https'
        assert gate['redirectUri'] == URL, 'redirectUri %r != %r' % (gate['redirectUri'], URL)
        assert not gate['localShell'], 'web version must not detect desktop shell'
        assert gate['version'] == '2.0.0', 'unexpected version: %r' % (gate['version'],)
        assert not gate['hidden'] and gate['gated'], 'live web app must show the gate without connected services'
        assert gate['cards'] == ['yandex', 'vk', 'spotify'], 'gate cards: %r' % (gate['cards'],)
        assert gate['tracks'] == 0 and gate['demoMeta'] == ['yandex', 'vk', 'spotify'], 'demo music still present: %r' % (gate,)
        assert gate['dl'] and gate['dl']['href'] == EXE and 'Скачать приложение' in gate['dl']['text'] and '2.0.0' in gate['dl']['text'], 'topbar download button wrong: %r' % (gate['dl'],)
        assert not gate['titlebar'], 'frameless titlebar must stay hidden in a normal browser'
        assert gate['themes'] == 8, 'themes count'

        # 2. Карточки сервисов компактные, «Как подключить» открывает инструкцию.
        pg.evaluate("() => { location.hash = '#/integrations'; return 1; }")
        pg.wait_for_timeout(900)
        integ = pg.evaluate("""() => ({
            cards: [...document.querySelectorAll('#view .prov-card')].map(c => c.id),
            features: document.querySelectorAll('#view .prov-features').length,
            steps: [...document.querySelectorAll('#view [data-action="provider-steps"]')].map(b => b.dataset.provider),
            yandex: (() => { const c = document.querySelector('#prov-yandex'); if (!c) return null; return {
                login: !!c.querySelector('[data-action="yandex-login"]'),
                client: !!c.querySelector('[data-provider-field="clientId"]'),
                tag: ((c.querySelector('.prov-tag') || {}).innerText || '').trim(),
                url: NP.providers.yandexUrl('/account/status'),
                oldApi: typeof NP.providers.yandexLogin !== 'undefined' || typeof NP.providers.yandexClientId !== 'undefined' }; })(),
            vk: (() => { const c = document.querySelector('#prov-vk'); const i = c && c.querySelector('[data-provider-field="token"]'); const a = c && c.querySelector('a.vk-login-btn');
                return { type: i ? i.type : null, href: a ? a.getAttribute('href') : '', target: a ? a.getAttribute('target') : '', text: a ? a.innerText.trim() : '',
                         label: ((i && i.closest('label') && i.closest('label').querySelector('.field-label')) || {}).innerText || '', prompt: !!(c && c.querySelector('.prov-hint')), old: !!(c && c.querySelector('[data-action="vk-login"]')) }; })(),
            spotify: (() => { const c = document.querySelector('#prov-spotify'); if (!c) return null;
                return { login: !!c.querySelector('[data-action="spotify-login"]'), loginText: ((c.querySelector('.spotify-login-btn') || {}).innerText || '').trim(),
                         client: !!c.querySelector('[data-provider-field="clientId"]'), redirect: ((c.querySelector('.field.readonly code') || {}).innerText || '').trim(),
                         copy: !!c.querySelector('[data-action="copy-text"]'), token: !!c.querySelector('details.prov-advanced [data-provider-field="token"]'),
                         old: !!c.querySelector('.prov-actions [data-action="connect-provider"]'), text: c.innerText }; })(),
            gateText: (document.querySelector('#gate') || {}).innerText || '', viewText: document.querySelector('#view').innerText || '',
        })""")
        print('integrations:', json.dumps({k: v for k, v in integ.items() if k != 'spotify'}, ensure_ascii=False), 'spotify=', json.dumps({k: v for k, v in (integ['spotify'] or {}).items() if k != 'text'}, ensure_ascii=False))
        assert integ['cards'] == ['prov-yandex', 'prov-vk', 'prov-spotify'] and integ['features'] == 0, 'integrations must be 3 compact cards: %r' % (integ['cards'],)
        assert integ['steps'] == ['yandex', 'vk', 'spotify'], 'steps buttons: %r' % (integ['steps'],)
        assert 'SoundCloud' not in integ['gateText'] and 'SoundCloud' not in integ['viewText'] and '0 из 3' in integ['gateText'], 'gate/integrations must not mention SoundCloud'
        sp = integ['spotify']
        assert sp and sp['login'] and 'Войти через Spotify' in sp['loginText'] and sp['client'] and sp['redirect'] == URL and sp['copy'] and sp['token'] and not sp['old'], 'Spotify web card wrong: %r' % (sp,)
        assert 'превью' in sp['text'].lower() and 'окне' in sp['text'], 'Spotify web card must describe the popup login and previews'
        assert integ['yandex'] and integ['yandex']['login'] and not integ['yandex']['client'] and not integ['yandex']['oldApi'], 'yandex card wrong: %r' % (integ['yandex'],)
        assert ('яндекс' in integ['yandex']['tag'].lower() or 'код' in integ['yandex']['tag'].lower()) and integ['yandex']['url'].startswith('https://api.music.yandex.net/'), 'yandex device-flow tag/url: %r' % (integ['yandex'],)
        assert integ['vk']['type'] == 'password' and integ['vk']['href'] == pg.evaluate('() => NP.VK_AUTH_URL') and 'client_id=6767438' in integ['vk']['href'] and integ['vk']['target'] == '_blank', 'VK web login link wrong: %r' % (integ['vk'],)
        assert 'Войти через VK' in integ['vk']['text'] and 'Ссылка после входа' in integ['vk']['label'] and integ['vk']['prompt'] and not integ['vk']['old'], 'VK web card text wrong: %r' % (integ['vk'],)
        pg.evaluate("() => { document.querySelector('#view #prov-yandex [data-action=\"provider-steps\"]').click(); return 1; }")
        pg.wait_for_timeout(450)
        steps = pg.evaluate("() => { const m = document.querySelector('.steps-modal'); return m ? { title: ((m.querySelector('h2') || {}).innerText || '').trim(), items: m.querySelectorAll('.prov-steps-list li').length } : null; }")
        print('steps modal:', steps)
        assert steps and steps['title'] == 'Как подключить' and steps['items'] >= 3, 'steps modal broken: %r' % (steps,)
        pg.keyboard.press('Escape')
        pg.wait_for_timeout(350)

        # 3. «Что нового»: версии 2.0.0, 1.3.0, 1.2.0, 1.1.2, 1.1.1, 1.1.0 и 1.0.0, кнопка скачивания.
        pg.evaluate("() => { location.hash = '#/versions'; return 1; }")
        pg.wait_for_timeout(700)
        ver = pg.evaluate("""() => ({ title: ((document.querySelector('#view .page-title') || {}).innerText || '').trim(),
            releases: [...document.querySelectorAll('#view .release-ver b')].map(b => b.innerText.trim()),
            dl: [...document.querySelectorAll('#view a')].filter(a => /Скачать приложение/.test(a.innerText)).map(a => a.href) })""")
        print('versions:', json.dumps(ver, ensure_ascii=False))
        assert ver['title'] == 'Что нового' and '2.0.0' in ver['releases'] and '1.3.0' in ver['releases'] and '1.2.0' in ver['releases'] and '1.1.2' in ver['releases'] and '1.1.1' in ver['releases'] and '1.1.0' in ver['releases'] and '1.0.0' in ver['releases'], 'versions page wrong: %r' % (ver,)
        assert EXE in ver['dl'], 'versions download link missing'

        # 4. Лендинг: новые тексты, без упоминаний удалённого демо-каталога и битых картинок.
        pg.goto(SITE, wait_until='domcontentloaded', timeout=60000)
        pg.wait_for_timeout(800)
        # Картинки ниже первого экрана подгружаются лениво — прокручиваем к каждой и ждём загрузку.
        pg.evaluate("""async () => {
            const imgs = [...document.querySelectorAll('img')];
            for (const i of imgs) { i.loading = 'eager'; i.scrollIntoView({ block: 'center' }); await new Promise(r => setTimeout(r, 120)); }
            await Promise.all(imgs.map(i => i.complete ? 1 : new Promise(r => {
                i.addEventListener('load', r, { once: true }); i.addEventListener('error', r, { once: true }); setTimeout(r, 8000);
            })));
            window.scrollTo(0, 0);
        }""")
        pg.wait_for_timeout(200)
        site = pg.evaluate("""() => ({
            title: document.title, h1: ((document.querySelector('h1') || {}).innerText || '').replace(/\\s+/g, ' ').trim(),
            services: [...document.querySelectorAll('#services .svc-card')].map(c => ((c.querySelector('.svc-name b') || {}).innerText || '').trim()),
            imgs: [...document.querySelectorAll('img')].map(i => ({ src: i.getAttribute('src'), ok: i.complete && i.naturalWidth > 0 })),
            exeLinks: [...document.querySelectorAll('a')].filter(a => /releases\\/latest\\/download\\/Tishora\\.exe/.test(a.href)).length,
            hasFaq: /Куда делся демо-каталог/.test(document.body.innerText), hasNew: /1\\.3\\.1/.test(document.body.innerText), hasVk: /Войти через VK/.test(document.body.innerText),
            hasSoundcloudFaq: /Куда делся SoundCloud/.test(document.body.innerText), hasSpotifyPremiumFaq: /Почему Spotify требует Premium/.test(document.body.innerText), text: document.body.innerText.replace(/\\s+/g, ' '),
        })""")
        bad_imgs = [i for i in site['imgs'] if not i['ok']]
        print('site:', json.dumps({k: site[k] for k in ('title', 'services', 'exeLinks', 'hasFaq', 'hasNew', 'hasSoundcloudFaq')}, ensure_ascii=False), 'images=%d bad=%r' % (len(site['imgs']), bad_imgs))
        assert site['h1'].startswith('Твоя музыка'), 'landing hero missing'
        assert site['services'] == ['Яндекс Музыка', 'VK Музыка', 'Spotify'], 'landing services wrong: %r' % (site['services'],)
        assert not bad_imgs, 'broken landing images: %r' % (bad_imgs,)
        assert site['exeLinks'] >= 3 and site['hasFaq'] and site['hasNew'] and site['hasVk'] and site['hasSoundcloudFaq'] and site['hasSpotifyPremiumFaq'], 'landing content outdated'
        assert '3 сервиса музыки' in site['text'] and 'версия 2.0.0' in site['text'] and 'четыре компактные' not in site['text'] and 'Spotify Premium' in site['text'], 'landing stats/version/cards text outdated'

        print('console errors:', json.dumps(errors, ensure_ascii=False))
        print('console warnings:', json.dumps(warnings[:10], ensure_ascii=False))
        browser.close()

    # 5. Ссылка на exe действительно отдаёт файл.
    try:
        status, final, size = head_size(EXE)
        print('exe:', status, final, '%d KB' % (size // 1024))
        assert status == 200 and size > 10 * 1024 * 1024, 'exe download too small or failed: %r' % ((status, size),)
    except Exception as exc:
        print('exe check failed:', exc)
        raise

    if errors:
        raise SystemExit('live smoke: console errors')
    print('LIVE SMOKE OK')


if __name__ == '__main__':
    main()
