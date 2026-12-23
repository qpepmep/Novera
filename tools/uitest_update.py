# -*- coding: utf-8 -*-
"""E2E-тест автообновления настоящей копии dist\\Tishora.exe.

    python -X utf8 tools/uitest_update.py

Что делает:
1. Копирует dist\\Tishora.exe во временную папку и запускает копию на отдельном
   порту (47355) с изолированными APPDATA/LOCALAPPDATA, папкой обновлений и
   отладочным CDP-портом 9333.
2. Поднимает локальный mock GitHub API, который отдаёт «новый» выпуск 0.9.9
   с настоящим exe (тем же файлом) и корректным sha256; загрузка специально
   притормаживается, чтобы увидеть прогресс.
3. Через CDP проверяет: тост «Вышла версия 0.9.9» с кнопкой «Обновить», кнопку
   «Обновить до 0.9.9» в заголовке, баннер на «Что нового», раздел «Обновления»
   в настройках, окно обновления со списком изменений, кнопку «Позже», прогресс
   загрузки.
4. Нажимает «Обновить до 0.9.9» и ждёт: старый процесс завершился, файл
   Tishora.exe заменён (новый file id), новый процесс слушает тот же порт и
   отвечает на /__tishora/ping, Tishora.exe.old и скачанный файл удалены.
5. Переключает mock на текущую версию 0.1.3: новый процесс сам проверяет
   обновления, кнопка не появляется, в настройках — «У вас последняя версия»,
   ручная проверка показывает тост и не находит обновлений.

Скриншоты складываются в %TEMP%\\opencode\\tishora-shots (uitest-upd-*.png).
"""
import hashlib
import http.server
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

import psutil
from playwright.sync_api import sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE_SRC = os.path.join(ROOT, 'dist', 'Tishora.exe')
TMP_BASE = os.path.join(os.environ.get('TEMP', '.'), 'opencode')
SHOTS = os.path.join(TMP_BASE, 'tishora-shots')
os.makedirs(SHOTS, exist_ok=True)
PORT = 47355
CDP_PORT = int(os.environ.get('TISHORA_CDP', '9333'))
CDP = 'http://127.0.0.1:%d' % CDP_PORT
TARGET_URL = 'http://127.0.0.1:%d/' % PORT
FAKE_VER = '0.9.9'

FAILS = []


def check(cond, msg):
    if cond:
        print('  ok  ' + msg)
    else:
        print('  FAIL ' + msg)
        FAILS.append(msg)


def log(*a):
    print(*a)
    sys.stdout.flush()


class MockGitHub:
    def __init__(self, payload, sha):
        self.payload = payload
        self.sha = sha
        self.mode = 'new'
        self.throttle = True
        self.downloaded = 0
        self.download_requests = 0
        self.api_requests = 0
        self.lock = threading.Lock()
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = 'HTTP/1.1'

            def log_message(self, *a):
                pass

            def do_GET(self):
                if self.path.startswith('/releases/latest'):
                    with outer.lock:
                        outer.api_requests += 1
                        mode = outer.mode
                    ver = FAKE_VER if mode == 'new' else '0.1.3'
                    base = 'http://127.0.0.1:%d' % outer.port
                    rel = {
                        'tag_name': 'v' + ver,
                        'name': 'Tishora ' + ver,
                        'body': ('## Что нового в %s\n\n'
                                 '- Кнопка «Обновить до %s» прямо в заголовке окна\n'
                                 '- Автоматическая загрузка, проверка sha256 и перезапуск\n'
                                 '- Раздел «Обновления» в настройках\n\n'
                                 'Веб-версия обновляется при перезагрузке страницы.' % (ver, ver)),
                        'published_at': '2026-12-22T10:00:00Z',
                        'html_url': 'https://github.com/qpepmep/Tishora/releases/tag/v' + ver,
                        'draft': False,
                        'prerelease': False,
                        'assets': [{
                            'name': 'Tishora.exe',
                            'size': len(outer.payload),
                            'digest': 'sha256:' + outer.sha,
                            'browser_download_url': base + '/download/Tishora.exe',
                        }],
                    }
                    body = json.dumps(rel, ensure_ascii=False).encode('utf-8')
                    self.send_response(200)
                    self.send_header('Content-Type', 'application/json; charset=utf-8')
                    self.send_header('Content-Length', str(len(body)))
                    self.send_header('Connection', 'close')
                    self.end_headers()
                    self.wfile.write(body)
                    return
                if self.path.startswith('/download/Tishora.exe'):
                    with outer.lock:
                        outer.download_requests += 1
                        outer.downloaded = 0
                    data = outer.payload
                    self.send_response(200)
                    self.send_header('Content-Type', 'application/octet-stream')
                    self.send_header('Content-Length', str(len(data)))
                    self.send_header('Connection', 'close')
                    self.end_headers()
                    step = 256 * 1024
                    try:
                        for i in range(0, len(data), step):
                            chunk = data[i:i + step]
                            self.wfile.write(chunk)
                            self.wfile.flush()
                            with outer.lock:
                                outer.downloaded += len(chunk)
                            if outer.throttle:
                                time.sleep(0.045)
                    except Exception:
                        pass
                    return
                self.send_response(404)
                self.send_header('Content-Length', '0')
                self.end_headers()

        self.srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.port = self.srv.server_address[1]
        self.thread = threading.Thread(target=self.srv.serve_forever, daemon=True)
        self.thread.start()

    @property
    def api(self):
        return 'http://127.0.0.1:%d/releases/latest' % self.port

    def close(self):
        try:
            self.srv.shutdown()
            self.srv.server_close()
        except Exception:
            pass


def cdp_pages():
    try:
        with urllib.request.urlopen(CDP + '/json/list', timeout=1.5) as r:
            return json.loads(r.read().decode('utf-8', 'replace'))
    except Exception:
        return []


def wait_cdp_page(timeout=45.0, pg_ready=True):
    """Дождаться в CDP страницы Tishora на нашем порту и подключиться к ней."""
    end = time.monotonic() + timeout
    last = None
    while time.monotonic() < end:
        pages = cdp_pages()
        target = None
        for p in pages:
            if isinstance(p, dict) and p.get('type') == 'page' and str(p.get('url') or '').startswith(TARGET_URL):
                target = p
                break
        if target is not None:
            try:
                browser = PS.chromium.connect_over_cdp(CDP)
                ctx = browser.contexts[0]
                pg = None
                for page in ctx.pages:
                    if page.url.startswith(TARGET_URL):
                        pg = page
                if pg is not None:
                    pg.wait_for_selector('#app:not(.booting)', timeout=int(max(5000, (end - time.monotonic()) * 1000)))
                    if pg_ready:
                        pg.wait_for_function("() => !!(window.NP && NP.updater && window.pywebview && window.pywebview.api)", timeout=15000)
                    return browser, pg
            except Exception as exc:
                last = exc
                time.sleep(0.3)
                continue
        time.sleep(0.25)
    raise RuntimeError('CDP page %s not ready: last=%r pages=%r' % (TARGET_URL, last, [p.get('url') for p in cdp_pages()]))


def find_process_by_exe(path):
    path = os.path.abspath(path).lower()
    out = []
    for pr in psutil.process_iter(['pid', 'exe', 'create_time']):
        try:
            exe = (pr.info.get('exe') or '').lower()
            if exe == path:
                out.append(pr)
        except Exception:
            pass
    return out


def wait_app_child(parent_pid, path, timeout=20.0):
    """PyInstaller onefile запускает родителя-загрузчик и дочерний процесс приложения (тот же exe)."""
    path = os.path.abspath(path).lower()
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        try:
            for c in psutil.Process(parent_pid).children(recursive=True):
                try:
                    if (c.exe() or '').lower() == path:
                        return c.pid
                except Exception:
                    pass
        except Exception:
            pass
        time.sleep(0.1)
    return None


def wait_new_process(path, old_pids, timeout=30.0):
    old_pids = set(old_pids or ())
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        for pr in find_process_by_exe(path):
            if pr.pid not in old_pids:
                return pr.pid
        time.sleep(0.15)
    return None


def ping():
    try:
        with urllib.request.urlopen(TARGET_URL + '__tishora/ping', timeout=3.0) as r:
            return json.loads(r.read().decode('utf-8', 'replace'))
    except Exception:
        return None


def shot(pg, name):
    path = os.path.join(SHOTS, name + '.png')
    try:
        pg.screenshot(path=path)
    except Exception as exc:
        log('screenshot failed:', exc)
    return path


def ev(pg, js, arg=None):
    return pg.evaluate(js, arg) if arg is not None else pg.evaluate(js)


def wait_for(pg, fn, timeout=20.0, interval=200):
    end = time.monotonic() + timeout
    last = None
    while time.monotonic() < end:
        try:
            last = fn()
            if last:
                return last
        except Exception as exc:
            last = 'E:' + str(exc)
        pg.wait_for_timeout(interval)
    return last


def main():
    global PS
    if not os.path.isfile(EXE_SRC):
        print('нет %s — сначала соберите exe (PyInstaller Tishora.spec)' % EXE_SRC)
        return 2
    work = tempfile.mkdtemp(prefix='tishora-upd-e2e-', dir=TMP_BASE if os.path.isdir(TMP_BASE) else None)
    exe = os.path.join(work, 'Tishora.exe')
    appdata = os.path.join(work, 'appdata')
    localappdata = os.path.join(work, 'localappdata')
    upd_dir = os.path.join(work, 'updates')
    for d in (appdata, localappdata, upd_dir):
        os.makedirs(d, exist_ok=True)
    shutil.copy2(EXE_SRC, exe)
    with open(EXE_SRC, 'rb') as f:
        payload = f.read()
    sha = hashlib.sha256(payload).hexdigest()
    st_old = os.stat(exe)
    log('exe:', exe, 'size=%d' % len(payload), 'sha256=%s' % sha[:16], 'ino=%s' % getattr(st_old, 'st_ino', '?'))

    mock = MockGitHub(payload, sha)
    log('mock api:', mock.api)
    env = os.environ.copy()
    for k in ('TISHORA_UPDATE_API', 'TISHORA_UPDATE_DIR', 'TISHORA_REMOTE_DEBUG', 'TISHORA_CDP', 'TISHORA_VK_AUTH_URL', 'TISHORA_HTTP_LOG'):
        env.pop(k, None)
    env['APPDATA'] = appdata
    env['LOCALAPPDATA'] = localappdata
    env['TISHORA_UPDATE_API'] = mock.api
    env['TISHORA_UPDATE_DIR'] = upd_dir
    env['TISHORA_REMOTE_DEBUG'] = str(CDP_PORT)

    proc = None
    new_pid = None
    ok = False
    pg = None
    try:
        log('launch old exe --port %d ...' % PORT)
        proc = subprocess.Popen([exe, '--port', str(PORT)], cwd=work, env=env)
        old_pid = proc.pid
        old_app_pid = wait_app_child(proc.pid, exe)
        old_pids = {proc.pid, old_app_pid}
        log('launcher pid:', old_pid, 'app pid:', old_app_pid)
        check(bool(old_app_pid), 'процесс приложения найден (pid %r)' % (old_app_pid,))

        with sync_playwright() as p:
            PS = p
            browser, pg = wait_cdp_page()
            errors = []
            pg.on('console', lambda m: errors.append(m.text) if m.type == 'error' else None)
            pg.on('pageerror', lambda e: errors.append('PAGEERROR: ' + str(e)))

            # ---- 1. авто-проверка, кнопка в заголовке, тост
            got_chip = wait_for(pg, lambda: ev(pg, """() => { const c = document.querySelector('#update-chip'); if (!c || c.hidden) return null;
                const r = c.getBoundingClientRect(); return { text: c.innerText.trim(), w: Math.round(r.width), h: Math.round(r.height), visible: !!c.offsetParent, phase: NP.updater.phase(), latest: NP.updater.snapshot && NP.updater.snapshot.latest }; }"""), timeout=25)
            log('chip:', got_chip)
            check(isinstance(got_chip, dict) and got_chip['visible'] and got_chip['text'] == 'Обновить до ' + FAKE_VER, 'в заголовке появилась кнопка «Обновить до %s»' % FAKE_VER)
            check(isinstance(got_chip, dict) and got_chip['phase'] == 'available' and got_chip['latest'] == FAKE_VER, 'состояние обновления: available, latest=%s' % FAKE_VER)
            check(isinstance(got_chip, dict) and got_chip['w'] > 80 and got_chip['h'] >= 22, 'кнопка обновления видима и кликабельна (%r)' % (got_chip,))
            toast = ev(pg, """() => { const t = [...document.querySelectorAll('#toasts .toast')].find((x) => x.classList.contains('show'));
                return t ? { msg: (t.querySelector('.toast-msg') || {}).innerText || '', sub: (t.querySelector('.toast-sub') || {}).innerText || '', action: ((t.querySelector('.toast-action') || {}).innerText || '').trim() } : null; }""")
            log('toast:', toast)
            check(toast and 'Вышла версия ' + FAKE_VER in toast['msg'] and toast['action'] == 'Обновить', 'тост «Вышла версия %s» с кнопкой «Обновить»' % FAKE_VER)
            shot(pg, 'uitest-upd-chip')

            # ---- 2. баннер на «Что нового»
            ev(pg, "() => { location.hash = '#/versions'; return 1; }")
            pg.wait_for_timeout(650)
            ban = ev(pg, """() => { const b = document.querySelector('#upd-banner'); if (!b) return null; const r = b.getBoundingClientRect();
                return { hidden: b.hidden, visible: !!b.offsetParent && r.height > 20, title: (b.querySelector('#upd-banner-title') || {}).innerText || '',
                         sub: (b.querySelector('#upd-banner-sub') || {}).innerText || '', btn: (b.querySelector('#upd-banner-btn') || {}).innerText.trim() || '',
                         action: (b.querySelector('#upd-banner-btn') || {}).dataset.action || '' }; }""")
            log('banner:', ban)
            check(ban and ban['visible'] and not ban['hidden'] and ('Доступна версия ' + FAKE_VER) in ban['title'] and ('Обновить до ' + FAKE_VER) in ban['btn'] and ban['action'] == 'update-open',
                  'на странице «Что нового» виден баннер «Доступна версия %s» с кнопкой' % FAKE_VER)
            shot(pg, 'uitest-upd-banner')

            # ---- 3. настройки → раздел «Обновления»
            ev(pg, "() => { NP.closeAllModals(); const b = [...document.querySelectorAll('[data-action=\"open-settings\"]')].find((x) => x.offsetParent) || document.querySelector('[data-action=\"open-settings\"]'); b.click(); return 1; }")
            pg.wait_for_timeout(600)
            st = ev(pg, """() => { const b = document.querySelector('#set-update'); if (!b) return null; const a = b.querySelector('.js-upd-action'); const c = b.querySelector('.js-upd-check');
                return { status: (b.querySelector('.js-upd-status') || {}).innerText || '', note: (b.querySelector('.js-upd-note') || {}).innerText || '',
                         checkVisible: !!(c && c.offsetParent), checkText: c ? c.innerText.trim() : '', actionHidden: !!(a && (a.hidden || !a.offsetParent)), actionText: a ? a.innerText.trim() : '',
                         action: a ? a.dataset.action : '' }; }""")
            log('settings update section:', st)
            check(st and ('Доступна версия ' + FAKE_VER) in st['status'] and '0.1.3' in st['status'], 'в настройках видно: доступна версия %s, сейчас 0.1.3' % FAKE_VER)
            check(st and st['checkVisible'] and 'Проверить обновления' in st['checkText'], 'в настройках есть кнопка «Проверить обновления»')
            check(st and not st['actionHidden'] and ('Обновить до ' + FAKE_VER) in st['actionText'] and st['action'] == 'update-open', 'в настройках есть кнопка «Обновить до %s»' % FAKE_VER)
            check(st and len(st['note']) > 30 and 'GitHub' in st['note'], 'в настройках есть пояснение про обновления')
            shot(pg, 'uitest-upd-settings')
            ev(pg, "() => { NP.closeAllModals(); location.hash = '#/'; return 1; }")
            pg.wait_for_timeout(500)

            # ---- 4. окно обновления, «Позже», затем запуск установки
            ev(pg, "() => document.querySelector('#update-chip').click()")
            pg.wait_for_timeout(600)
            modal = ev(pg, """() => { const m = document.querySelector('.update-modal'); if (!m) return null; const r = m.getBoundingClientRect();
                return { title: ((m.querySelector('h2') || {}).innerText || '').trim(), eyebrow: ((m.querySelector('.modal-eyebrow') || {}).innerText || '').trim(),
                         visible: r.width > 200 && r.height > 150, vers: ((m.querySelector('.upd-vers') || {}).innerText || '').replace(/\\s+/g, ' ').trim(),
                         items: [...m.querySelectorAll('.upd-notes li')].map((x) => x.innerText.trim()), notes: (m.querySelector('.upd-notes') || {}).innerText || '',
                         meta: ((m.querySelector('.upd-meta') || {}).innerText || '').trim(),
                         primary: ((m.querySelector('.modal-foot [data-action=\"update-install\"]') || {}).innerText || '').trim(),
                         primaryVisible: !!m.querySelector('.modal-foot [data-action=\"update-install\"]'),
                         later: !!m.querySelector('.modal-foot [data-action=\"update-later\"]'),
                         links: [...m.querySelectorAll('.upd-links a')].map((a) => a.innerText.trim()) }; }""")
            log('modal:', json.dumps(modal, ensure_ascii=False))
            check(modal and modal['visible'] and ('Вышла версия ' + FAKE_VER) in modal['title'], 'открылось окно «Вышла версия %s»' % FAKE_VER)
            check(modal and '0.1.3' in modal['vers'] and FAKE_VER in modal['vers'], 'в окне показаны текущая 0.1.3 и новая версия %s' % FAKE_VER)
            check(modal and len(modal['items']) >= 2 and 'Кнопка «Обновить до' in modal['notes'], 'в окне показан список изменений выпуска')
            check(modal and 'МБ' in modal['meta'], 'в окне показан размер файла обновления (%r)' % (modal and modal['meta'],))
            check(modal and modal['primaryVisible'] and ('Обновить до ' + FAKE_VER) in modal['primary'] and modal['later'], 'в окне есть кнопки «Позже» и «Обновить до %s»' % FAKE_VER)
            check(modal and any('Скачать вручную' in x for x in modal['links']), 'в окне есть ссылка «Скачать вручную»')
            shot(pg, 'uitest-upd-modal')

            ev(pg, "() => document.querySelector('.update-modal [data-action=\"update-later\"]').click()")
            pg.wait_for_timeout(500)
            check(ev(pg, "() => !document.querySelector('.update-modal') && !document.querySelector('#update-chip').hidden"), 'кнопка «Позже» закрывает окно, кнопка в заголовке остаётся')
            ev(pg, "() => document.querySelector('#update-chip').click()")
            pg.wait_for_timeout(550)
            check(ev(pg, "() => !!document.querySelector('.update-modal')"), 'окно обновления открывается снова по кнопке в заголовке')

            # Клик «Обновить до 0.9.9» запускает загрузку с прогрессом.
            ev(pg, "() => document.querySelector('.update-modal [data-action=\"update-install\"]').click()")
            progress = []
            phases = set()
            shot_taken = False
            end = time.monotonic() + 25
            while time.monotonic() < end:
                try:
                    stt = ev(pg, """() => { const c = document.querySelector('#update-chip'); const m = document.querySelector('.update-modal'); const s = NP.updater.snapshot || {};
                        return { phase: s.phase || '', prog: s.progress || 0, received: s.received || 0,
                                 chip: c ? c.innerText.trim() : '', modalText: m ? ((m.querySelector('.upd-progress') || {}).innerText || '').replace(/\\s+/g, ' ').trim() : '',
                                 bar: m && m.querySelector('[data-upd-bar]') ? (m.querySelector('[data-upd-bar]').style.width || '') : '',
                                 primaryDisabled: !!(m && m.querySelector('.modal-foot .btn.primary') && m.querySelector('.modal-foot .btn.primary').disabled),
                                 modalOpen: !!m }; }""")
                except Exception:
                    break
                phases.add(stt['phase'])
                if stt['modalOpen'] and stt['phase'] == 'downloading':
                    progress.append((stt['prog'], stt['chip'], stt['modalText'], stt['bar']))
                    if not shot_taken and stt['prog'] >= 0.12:
                        shot_taken = True
                        shot(pg, 'uitest-upd-progress')
                    if len(progress) >= 40:
                        break
                if stt['phase'] in ('ready', 'installing', 'error') and progress:
                    break
                if stt['phase'] == 'error':
                    log('download error:', ev(pg, "() => NP.updater.snapshot"))
                    break
                pg.wait_for_timeout(180)
            log('phases seen:', sorted(phases), 'progress samples:', len(progress))
            if progress:
                log('  first:', progress[0], 'max:', progress[-1])
            check('downloading' in phases and len(progress) >= 2, 'после нажатия «Обновить до %s» пошла загрузка' % FAKE_VER)
            pcts = [int(round(x[0] * 100)) for x in progress]
            check(len(pcts) >= 2 and max(pcts) > min(pcts) and max(pcts) > 0, 'прогресс загрузки растёт: %r' % (pcts[:12],))
            check(any('Загрузка…' in x[1] and '%' in x[1] for x in progress), 'кнопка в заголовке показывает «Загрузка… N%%»')
            check(any('Загрузка…' in x[2] and 'МБ' in x[2] for x in progress), 'в окне показан прогресс и объём загрузки')
            check(any(x[3] and x[3] != '2%' for x in progress), 'полоса прогресса в окне двигается')
            check(mock.download_requests == 1 and mock.downloaded == len(payload), 'файл скачан с mock-сервера целиком (%d из %d байт)' % (mock.downloaded, len(payload)))

            # ---- 5. старый процесс приложения завершается сам, загрузчик уходит следом
            exited = False
            end = time.monotonic() + 45
            while time.monotonic() < end:
                alive_app = bool(old_app_pid) and psutil.pid_exists(old_app_pid)
                if not alive_app and proc.poll() is not None:
                    exited = True
                    break
                try:
                    pg.wait_for_timeout(150)
                except Exception:
                    time.sleep(0.15)
            log('old process exit code:', proc.poll() if exited else None, 'old app alive:', bool(old_app_pid) and psutil.pid_exists(old_app_pid))
            check(exited and proc.returncode == 0, 'старый процесс Tishora.exe завершился после установки (код %r)' % (proc.returncode if exited else None,))

            # mock теперь отдаёт текущую версию — новый процесс не должен предлагать обновление
            mock.mode = 'current'
            new_pid = wait_new_process(exe, old_pids, timeout=30)
            log('new pid:', new_pid, 'old pids:', sorted(x for x in old_pids if x))
            check(bool(new_pid) and new_pid not in old_pids, 'запустился новый процесс Tishora.exe (pid %r)' % (new_pid,))
            pinfo = None
            end = time.monotonic() + 25
            while time.monotonic() < end:
                pinfo = ping()
                if pinfo and pinfo.get('app') == 'Tishora':
                    break
                time.sleep(0.2)
            log('new ping:', pinfo)
            check(pinfo and pinfo.get('app') == 'Tishora' and pinfo.get('appVersion') == '0.1.3' and pinfo.get('update') is True, 'новый процесс поднял сервер на том же порту %d' % PORT)

            # ---- 6. файл на диске заменён, .old и скачанный файл убраны
            st_new = os.stat(exe)
            replaced = (getattr(st_new, 'st_ino', 0) != getattr(st_old, 'st_ino', 0)) or (st_new.st_ctime_ns != st_old.st_ctime_ns)
            log('exe stat old ino=%r ctime=%r -> new ino=%r ctime=%r' % (getattr(st_old, 'st_ino', '?'), st_old.st_ctime_ns, getattr(st_new, 'st_ino', '?'), st_new.st_ctime_ns))
            check(st_new.st_size == len(payload) and replaced, 'Tishora.exe заменён новым файлом (размер и file id изменились)')
            old_file = exe + '.old'
            end = time.monotonic() + 12
            while time.monotonic() < end and os.path.exists(old_file):
                time.sleep(0.25)
            check(not os.path.exists(old_file), 'старый файл Tishora.exe.old удалён после перезапуска')
            left = []
            end = time.monotonic() + 8
            while time.monotonic() < end:
                left = [n for n in os.listdir(upd_dir) if n.lower().endswith(('.exe', '.part'))]
                if not left:
                    break
                time.sleep(0.25)
            check(not left, 'скачанный файл обновления удалён из папки Updates: %r' % (left,))
            alive_now = [pr.pid for pr in find_process_by_exe(exe)]
            check(old_app_pid not in alive_now and old_pid not in alive_now and new_pid in alive_now, 'старый процесс больше не работает, жив только новый: %r' % (alive_now,))

            # ---- 7. страница нового процесса: обновление не предлагается
            browser2, pg2 = wait_cdp_page(timeout=45)
            errs2 = []
            pg2.on('console', lambda m: errs2.append(m.text) if m.type == 'error' else None)
            pg2.on('pageerror', lambda e: errs2.append('PAGEERROR: ' + str(e)))
            pg2.wait_for_timeout(500)
            pg = pg2  # дальше скриншоты и проверки — на новой странице
            got = wait_for(pg2, lambda: ev(pg2, """() => { const s = NP.updater.snapshot; return (s && (s.phase === 'uptodate' || s.phase === 'available') && NP.updater.supported) ? { phase: s.phase, latest: s.latest, chipHidden: document.querySelector('#update-chip').hidden, ver: NP.APP_VERSION, api: Object.keys(window.pywebview.api).filter((k) => k.indexOf('update') === 0).sort() } : null; }"""), timeout=20)
            log('new process state:', got)
            check(isinstance(got, dict) and got['phase'] == 'uptodate' and got['latest'] == '' and got['chipHidden'], 'новый процесс проверил обновления и не показывает кнопку (версия 0.1.3 последняя)')
            check(isinstance(got, dict) and got['ver'] == '0.1.3' and set(got['api']) >= {'update_check', 'update_status', 'update_download', 'update_install'}, 'новый процесс отдаёт API обновления и версию 0.1.3')
            check(ev(pg2, "() => document.querySelector('#update-chip').hidden && document.querySelector('#upd-banner') === null"), 'на странице нет видимой кнопки/баннера обновления')
            ev(pg2, "() => { location.hash = '#/versions'; return 1; }")
            pg2.wait_for_timeout(600)
            ban2 = ev(pg2, "() => { const b = document.querySelector('#upd-banner'); return b ? { hidden: b.hidden, visible: !!b.offsetParent } : null; }")
            check(ban2 and ban2['hidden'] and not ban2['visible'], 'на «Что нового» баннер обновления скрыт')
            ev(pg2, "() => { const b = [...document.querySelectorAll('[data-action=\"open-settings\"]')].find((x) => x.offsetParent) || document.querySelector('[data-action=\"open-settings\"]'); b.click(); return 1; }")
            pg2.wait_for_timeout(600)
            st2 = ev(pg2, """() => { const b = document.querySelector('#set-update'); if (!b) return null; const a = b.querySelector('.js-upd-action'); const c = b.querySelector('.js-upd-check');
                return { status: (b.querySelector('.js-upd-status') || {}).innerText || '', note: (b.querySelector('.js-upd-note') || {}).innerText || '', checkVisible: !!(c && c.offsetParent), actionHidden: !!(a && (a.hidden || !a.offsetParent)) }; }""")
            log('new settings:', st2)
            check(st2 and 'последняя версия' in st2['status'] and '0.1.3' in st2['status'] and st2['checkVisible'] and st2['actionHidden'], 'в настройках: «У вас последняя версия — 0.1.3», кнопки обновления нет')
            shot(pg2, 'uitest-upd-uptodate')
            # ручная проверка обновлений
            ev(pg2, "() => document.querySelector('#set-update .js-upd-check').click()")
            pg2.wait_for_timeout(1800)
            toast2 = ev(pg2, "() => { const t = [...document.querySelectorAll('#toasts .toast')].find((x) => x.classList.contains('show')); return t ? t.innerText.replace(/\\s+/g, ' ').trim() : ''; }")
            st2b = ev(pg2, "() => ((document.querySelector('#set-update .js-upd-status') || {}).innerText || '')")
            log('manual check toast:', toast2, '| status:', st2b)
            check('У вас последняя версия' in toast2 and 'последняя версия' in st2b, 'ручная проверка: тост «У вас последняя версия», статус не меняется')
            check(ev(pg2, "() => document.querySelector('#update-chip').hidden"), 'после ручной проверки кнопка обновления не появляется')
            check(not errs2, 'нет ошибок в консоли нового процесса: %r' % (errs2[:5],))
            ok = True
            log('console errors old page:', errors[:5])

    finally:
        try:
            if proc is not None and proc.poll() is None:
                proc.kill()
                proc.wait(timeout=5)
        except Exception:
            pass
        candidates = [pr.pid for pr in find_process_by_exe(exe)]
        if new_pid:
            candidates.append(new_pid)
        for pid in set(candidates):
            try:
                if psutil.pid_exists(pid):
                    pr = psutil.Process(pid)
                    if os.path.abspath(pr.exe() or '').lower() == os.path.abspath(exe).lower():
                        pr.kill()
            except Exception:
                pass
        mock.close()
        if ok and not os.environ.get('TISHORA_KEEP'):
            time.sleep(0.5)
            shutil.rmtree(work, ignore_errors=True)
        else:
            log('temp work dir kept:', work)

    print()
    if FAILS:
        print('FAILED %d:' % len(FAILS))
        for f in FAILS:
            print(' - ' + f)
        return 1
    if not ok:
        print('тест не дошёл до конца')
        return 1
    print('E2E автообновления прошёл')
    return 0


PS = None

if __name__ == '__main__':
    sys.exit(main())
