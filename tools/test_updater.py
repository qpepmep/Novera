# -*- coding: utf-8 -*-
"""Юнит-тесты логики автообновления Tishora без запуска exe.

    python -X utf8 tools/test_updater.py

Проверяют: сравнение версий, разбор ответа GitHub API, запрет сторонних URL,
скачивание с проверкой размера/sha256/MZ, показ ошибок при неверной контрольной
сумме и подмену работающего exe через swap_executable.
"""
import hashlib
import http.server
import json
import os
import shutil
import sys
import tempfile
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
import launcher  # noqa: E402


FAILS = []


def check(cond, msg):
    if cond:
        print('  ok  ' + msg)
    else:
        print('  FAIL ' + msg)
        FAILS.append(msg)


class MockGitHub:
    """Мини-сервер: /releases/latest отдаёт JSON, /download/Tishora.exe — байты файла."""

    def __init__(self):
        self.payload = b''
        self.release = {}
        self.status = 200
        self.delay = 0.0
        self.requests = []
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def do_GET(self):
                outer.requests.append(self.path)
                if outer.delay:
                    time.sleep(outer.delay)
                if self.path.startswith('/releases/latest'):
                    if outer.status != 200:
                        self.send_response(outer.status)
                        self.end_headers()
                        return
                    body = json.dumps(outer.release).encode('utf-8')
                    self.send_response(200)
                    self.send_header('Content-Type', 'application/json')
                    self.send_header('Content-Length', str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                    return
                if self.path.startswith('/download/Tishora.exe'):
                    body = outer.payload
                    self.send_response(200)
                    self.send_header('Content-Type', 'application/octet-stream')
                    self.send_header('Content-Length', str(len(body)))
                    self.end_headers()
                    try:
                        step = max(1, len(body) // 4)
                        for i in range(0, len(body), step):
                            self.wfile.write(body[i:i + step])
                            self.wfile.flush()
                            if outer.delay:
                                time.sleep(outer.delay)
                    except Exception:
                        pass
                    return
                self.send_response(404)
                self.end_headers()

        self.srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.port = self.srv.server_address[1]
        self.thread = threading.Thread(target=self.srv.serve_forever, daemon=True)
        self.thread.start()

    @property
    def api(self):
        return 'http://127.0.0.1:%d/releases/latest' % self.port

    def set_release(self, version='0.9.9', body=None, data=None, digest=None, size=None):
        if data is None:
            data = b'MZ' + b'\x90' * 4094
        self.payload = data
        if digest is None:
            digest = 'sha256:' + hashlib.sha256(data).hexdigest()
        self.release = {
            'tag_name': 'v' + version,
            'name': 'Tishora ' + version,
            'body': '## Что нового\n\n- Обновление в один клик\n- Кнопка «Обновить до %s»' % version,
            'published_at': '2026-12-22T10:00:00Z',
            'html_url': 'https://github.com/qpepmep/Tishora/releases/tag/v' + version,
            'draft': False,
            'prerelease': False,
            'assets': [{
                'name': 'Tishora.exe',
                'size': len(data) if size is None else size,
                'digest': digest,
                'browser_download_url': '%s/download/Tishora.exe' % self.api.rsplit('/releases/', 1)[0],
            }],
        }

    def close(self):
        try:
            self.srv.shutdown()
            self.srv.server_close()
        except Exception:
            pass


def wait_phase(mgr, phases, timeout=8.0):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        snap = mgr.snapshot()
        if snap['phase'] in phases:
            return snap
        time.sleep(0.03)
    return mgr.snapshot()


def main():
    print('== версии и разбор релиза ==')
    check(launcher.version_tuple('1.10.2') == (1, 10, 2, 0), 'version_tuple 1.10.2')
    check(launcher.version_tuple('v1.2') == (1, 2, 0, 0), 'version_tuple v1.2')
    check(launcher.version_newer('0.1.10', '0.1.9'), '0.1.10 новее 0.1.9')
    check(not launcher.version_newer('0.1.3', '0.1.3'), 'равные версии не новее')
    check(not launcher.version_newer('0.0.4-бета', '0.1.3'), 'старая бета-версия не новее')
    check(launcher.APP_VERSION == '0.1.3', 'APP_VERSION читается из data.js: %r' % (launcher.APP_VERSION,))

    api = 'http://127.0.0.1:5555/releases/latest'
    good = {
        'tag_name': 'v0.9.9', 'name': 'Tishora 0.9.9', 'body': '- пункт', 'html_url': 'https://github.com/qpepmep/Tishora/releases/tag/v0.9.9',
        'assets': [{'name': 'Tishora.exe', 'size': 123, 'digest': 'sha256:' + 'a' * 64, 'browser_download_url': 'http://127.0.0.1:5555/download/Tishora.exe'}],
    }
    rel = launcher.parse_release(good, '0.1.3', api)
    check(rel and rel['latest'] == '0.9.9' and rel['size'] == 123 and rel['sha256'] == 'a' * 64, 'parse_release: новая версия и ассет разобраны')
    check(not launcher.parse_release(good, '0.9.9', api), 'parse_release: та же версия — обновления нет')
    check(not launcher.parse_release(dict(good, draft=True), '0.1.3', api), 'parse_release: черновик игнорируется')
    legacy = dict(good, tag_name='v2.0.0')
    check(not launcher.parse_release(legacy, '0.1.3', api), 'parse_release: старый тег v2.0.0 игнорируется')
    check(not launcher.parse_release(dict(good, prerelease=True), '0.1.3', api), 'parse_release: пререлиз игнорируется')
    check(not launcher.parse_release(dict(good, assets=[]), '0.1.3', api), 'parse_release: без ассета обновления нет')
    check(not launcher.parse_release(good, '0.1.3', 'https://api.github.com/repos/qpepmep/Tishora/releases/latest'), 'parse_release: чужой http-адрес ассета отклонён')
    evil = dict(good, assets=[dict(good['assets'][0], browser_download_url='https://evil.example.com/Tishora.exe')])
    check(not launcher.parse_release(evil, '0.1.3', api), 'parse_release: сторонний домен отклонён')
    check(launcher.parse_release(evil, '0.1.3', 'https://evil.example.com/releases/latest') is not None, 'parse_release: адрес с того же origin, что API, разрешён')
    bad_digest = dict(good, assets=[dict(good['assets'][0], digest='md5:abc')])
    check(launcher.parse_release(bad_digest, '0.1.3', api)['sha256'] == '', 'parse_release: нераспознанный digest не ломает разбор')
    check(launcher.update_url_allowed('https://github.com/qpepmep/Tishora/releases/download/v0.9.9/Tishora.exe'), 'URL github.com разрешён')
    check(launcher.update_url_allowed('https://objects.githubusercontent.com/abc'), 'URL objects.githubusercontent.com разрешён')
    check(not launcher.update_url_allowed('http://github.com/qpepmep/Tishora/releases/download/v0.9.9/Tishora.exe'), 'http:// на github.com запрещён')
    check(not launcher.update_url_allowed('https://github.com.evil.com/x.exe'), 'похожий домен запрещён')

    mock = MockGitHub()
    tmp = tempfile.mkdtemp(prefix='tishora-upd-test-')
    try:
        print('== проверка, загрузка и установка ==')
        mock.set_release('0.9.9')
        mgr = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        snap = mgr.check(force=True)
        check(snap['ok'] and snap['phase'] == 'available' and snap['latest'] == '0.9.9' and snap['canInstall'] is False, 'check: доступна версия 0.9.9')
        check('Обновление в один клик' in snap['notes'] and snap['pageUrl'].endswith('/v0.9.9'), 'check: описание и ссылка на выпуск')
        check(mgr.check(force=False)['phase'] == 'available' and len(mock.requests) == 1, 'check: повторный запрос берётся из кеша')

        snap = mgr.start_download()
        check(snap['phase'] in ('downloading', 'ready'), 'download: загрузка началась')
        snap = wait_phase(mgr, ('ready', 'error'))
        check(snap['phase'] == 'ready' and snap['progress'] == 1.0 and snap['canInstall'] is True, 'download: файл скачан и проверен (%s %r)' % (snap['phase'], snap.get('error')))
        saved = os.path.join(tmp, 'Tishora-0.9.9.exe')
        check(os.path.isfile(saved) and open(saved, 'rb').read() == mock.payload, 'download: файл лежит в папке обновлений')

        # install в нефrozen-режиме не подменяет exe (запуск из исходников)
        mgr_src = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=False, port=47399)
        snap = mgr_src.install()
        check(snap['phase'] == 'idle' and snap['frozen'] is False, 'install: из исходников установка недоступна (%r)' % (snap['phase'],))
        snap = mgr_src.check(force=True)
        check(snap['phase'] == 'ready', 'check: файл уже скачан')
        snap = mgr_src.install()
        check(snap['phase'] == 'ready' and snap['canInstall'] is False, 'install: из исходников установка не запускается')

        # уже скачанный файл переиспользуется после повторной проверки
        mgr2 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        snap = mgr2.check(force=True)
        check(snap['phase'] == 'ready' and snap['canInstall'] is True, 'check: ранее скачанный и проверенный файл сразу готов к установке')

        # неверная sha256
        mock.set_release('0.9.10', digest='sha256:' + '0' * 64)
        mgr3 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        mgr3.check(force=True)
        mgr3.start_download()
        snap = wait_phase(mgr3, ('ready', 'error'))
        check(snap['phase'] == 'error' and 'Контрольная сумма' in snap['error'], 'download: неверная sha256 отклоняется (%r)' % (snap.get('error'),))
        check(not os.path.isfile(os.path.join(tmp, 'Tishora-0.9.10.exe')), 'download: битый файл не сохраняется')

        # не тот размер
        mock.set_release('0.9.11', size=len(mock.payload) + 10, digest='sha256:' + hashlib.sha256(mock.payload).hexdigest())
        mgr4 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        mgr4.check(force=True)
        mgr4.start_download()
        snap = wait_phase(mgr4, ('ready', 'error'))
        check(snap['phase'] == 'error', 'download: несовпадение размера отклоняется (%r)' % (snap.get('error'),))

        # не exe (нет MZ)
        mock.set_release('0.9.12', data=b'not a windows binary at all' * 100)
        mgr5 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        mgr5.check(force=True)
        mgr5.start_download()
        snap = wait_phase(mgr5, ('ready', 'error'))
        check(snap['phase'] == 'error' and 'Windows' in snap['error'], 'download: файл без MZ отклоняется (%r)' % (snap.get('error'),))

        # обновления нет
        mock.set_release('0.1.3')
        mgr6 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        snap = mgr6.check(force=True)
        check(snap['phase'] == 'uptodate' and snap['latest'] == '', 'check: когда версия совпадает — uptodate без кнопки')

        # API недоступен
        mock.status = 500
        mgr7 = launcher.UpdateManager(current='0.1.3', api_url=mock.api, update_dir=tmp, frozen=True, port=47399)
        snap = mgr7.check(force=True)
        check(snap['phase'] == 'error' and snap['error'], 'check: ошибка сервера показывается понятным текстом (%r)' % (snap.get('error'),))
        mock.status = 200

        print('== подмена exe ==')
        work = tempfile.mkdtemp(prefix='tishora-swap-test-')
        try:
            target = os.path.join(work, 'Tishora.exe')
            src = os.path.join(work, 'new.exe')
            with open(target, 'wb') as f:
                f.write(b'MZOLD-EXE' + b'1' * 3000)
            with open(src, 'wb') as f:
                f.write(b'MZNEW-EXE' + b'2' * 3000)
            # подменяемый файл «запущен»: на Windows переименование открытого файла допустимо
            check(launcher.swap_executable(src, target), 'swap_executable: заменяет файл и делает .old')
            check(open(target, 'rb').read() == open(src, 'rb').read(), 'swap_executable: новый файл на месте')
            check(os.path.isfile(target + '.old') and open(target + '.old', 'rb').read().startswith(b'MZOLD'), 'swap_executable: старый exe сохранён как .old')
            check(not launcher.swap_executable(os.path.join(work, 'missing.exe'), target), 'swap_executable: отсутствующий источник — False')
            check(os.path.isfile(target), 'swap_executable: при ошибке исходный файл остаётся на месте')
        finally:
            shutil.rmtree(work, ignore_errors=True)
    finally:
        mock.close()
        shutil.rmtree(tmp, ignore_errors=True)

    print()
    if FAILS:
        print('FAILED %d:' % len(FAILS))
        for f in FAILS:
            print(' - ' + f)
        return 1
    print('все юнит-тесты обновления прошли')
    return 0


if __name__ == '__main__':
    sys.exit(main())
