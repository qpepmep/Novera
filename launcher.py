# -*- coding: utf-8 -*-
"""
Tishora launcher
---------------
Serves the bundled web app (docs/) on a stable local port with HTTP Range support
(needed for audio seeking), a small same-origin CORS proxy for music APIs
(/__tishora/proxy?url=... — only api.music.yandex.net, api.vk.ru/api.vk.com and *.yandex.net
for Yandex track download-info; Spotify works directly because its API supports CORS)
and opens it in a frameless native window via pywebview + Edge WebView2 with its own
titlebar controls. Falls back to the default browser if the native shell is unavailable.

Flags:
  --debug      open DevTools and enable browser accelerators / context menu
  --browser    open in the system default browser instead of a native window
  --port N     preferred HTTP port (default 47317)
  --no-window  only run the server (for development / tests)
"""
import os
import sys
import socket
import threading
import time
import json
import re
import hashlib
import shutil
import subprocess
import urllib.parse
import urllib.request
import urllib.error
import posixpath
import webbrowser
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

APP_NAME = 'Tishora'
APP_BUILD = '2026.12.22.10'  # сборка оболочки: старая запущенная версия не переиспользуется новой и не мешает автообновлению
DEFAULT_PORT = 47317
# Автообновление: последний выпуск на GitHub → ассет Tishora.exe (размер и sha256 из ответа API).
UPDATE_API_URL = 'https://api.github.com/repos/qpepmep/Tishora/releases/latest'
UPDATE_RELEASES_URL = 'https://github.com/qpepmep/Tishora/releases'
UPDATE_ASSET_NAME = 'Tishora.exe'
UPDATE_CACHE_SECONDS = 600
UPDATE_MAX_API_BYTES = 512 * 1024
UPDATE_ALLOWED_HOSTS = {'github.com', 'api.github.com', 'objects.githubusercontent.com', 'release-assets.githubusercontent.com'}
UPDATE_ALLOWED_SUFFIXES = ('.githubusercontent.com',)
# Вход в VK Музыку (implicit flow официального приложения «VK Музыка», client_id 6767438):
# после входа VK перенаправляет на https://oauth.vk.ru/blank.html#access_token=… — этот адрес
# и ловит окно входа. Старый client_id 6287487 VK больше не пускает через страницу входа
# («Unknown method passed [3]» на шаге ввода телефона/почты).
VK_AUTH_URL = ('https://oauth.vk.com/authorize?client_id=6767438&scope=audio%2Coffline'
               '&redirect_uri=https%3A%2F%2Foauth.vk.com%2Fblank.html&display=page&response_type=token&revoke=1')
VK_AUTH_HOSTS = {'oauth.vk.ru', 'oauth.vk.com', 'vk.com', 'm.vk.com', 'vk.ru', 'm.vk.ru'}
VK_TEST_TOKEN = 'vk1.a.mock-token'
# Вход в Spotify (Authorization Code + PKCE): после согласия Spotify перенаправляет на
# loopback-адрес локального сервера /__tishora/spotify/callback?code=…&state=… — его и ловит
# встроенное окно. Порт Spotify разрешает любой, путь должен совпадать с Redirect URI в карточке.
SPOTIFY_AUTH_HOST = 'accounts.spotify.com'
SPOTIFY_CALLBACK_PATH = '/__tishora/spotify/callback'
SPOTIFY_TEST_PREFIX = '/__tishora/spotify-test'
SPOTIFY_TEST_TOKEN = 'sp-test-access'
SPOTIFY_TEST_REFRESH = 'sp-test-refresh'
PORT_TRIES = 40
PROXY_HOSTS = {'api.music.yandex.net', 'api.vk.ru', 'api.vk.com'}
PROXY_SUFFIXES = ('.yandex.net',)  # storage.mds.yandex.net и др. — download-info для потоков
PROXY_MAX_BYTES = 8 * 1024 * 1024

MIME = {
    '.html': 'text/html; charset=utf-8',
    '.htm': 'text/html; charset=utf-8',
    '.js': 'application/javascript; charset=utf-8',
    '.mjs': 'application/javascript; charset=utf-8',
    '.css': 'text/css; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.svg': 'image/svg+xml',
    '.png': 'image/png',
    '.jpg': 'image/jpeg',
    '.jpeg': 'image/jpeg',
    '.webp': 'image/webp',
    '.ico': 'image/x-icon',
    '.mp3': 'audio/mpeg',
    '.wav': 'audio/wav',
    '.ogg': 'audio/ogg',
    '.flac': 'audio/flac',
    '.m4a': 'audio/mp4',
    '.woff2': 'font/woff2',
    '.woff': 'font/woff',
    '.txt': 'text/plain; charset=utf-8',
    '.map': 'application/json; charset=utf-8',
}


_SP_TEST_WAV = [None]


def _sp_test_wav():
    """Короткий моно-WAV (440 Гц) для тестового превью Spotify в заглушке launcher.py."""
    if _SP_TEST_WAV[0] is None:
        import io
        import math
        import struct
        import wave
        sr, seconds, freq = 22050, 1.5, 440.0
        frames = bytearray()
        for i in range(int(sr * seconds)):
            v = int(9000 * math.sin(2 * math.pi * freq * i / sr))
            frames += struct.pack('<h', v)
        buf = io.BytesIO()
        with wave.open(buf, 'wb') as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(sr)
            w.writeframes(bytes(frames))
        _SP_TEST_WAV[0] = buf.getvalue()
    return _SP_TEST_WAV[0]


def resource_dir():
    """Folder that contains the web app (works both from source and PyInstaller onefile)."""
    if getattr(sys, 'frozen', False) and hasattr(sys, '_MEIPASS'):
        return os.path.join(sys._MEIPASS, 'docs')
    return os.path.join(os.path.dirname(os.path.abspath(__file__)), 'docs')


APP_DIR = os.path.abspath(resource_dir())


# ============================================================================
# Автообновление (Tishora.exe): проверка последнего выпуска на GitHub,
# загрузка Tishora.exe, проверка размера/sha256/PE-заголовка и замена файла.
# ============================================================================

def read_app_version():
    """Версия приложения из встроенного docs/js/data.js (NP.APP_VERSION)."""
    try:
        with open(os.path.join(APP_DIR, 'js', 'data.js'), 'r', encoding='utf-8', errors='replace') as f:
            text = f.read(131072)
        m = re.search(r"NP\.APP_VERSION\s*=\s*['\"]([^'\"]+)['\"]", text)
        if m:
            return m.group(1).strip()
    except Exception:
        pass
    return '0.0.0'


APP_VERSION = read_app_version()


def version_tuple(v):
    """'1.10.2' -> (1, 10, 2, 0); нечисловые хвосты отбрасываются."""
    parts = []
    for p in re.split(r'[.\-+_]', str(v or '').strip().lstrip('vV'))[:4]:
        m = re.match(r'^(\d+)', p)
        parts.append(int(m.group(1)) if m else 0)
    while len(parts) < 4:
        parts.append(0)
    return tuple(parts)


def version_newer(latest, current):
    return version_tuple(latest) > version_tuple(current)


def is_release_version(v):
    return bool(re.match(r'^\d+(?:\.\d+){1,3}$', str(v or '').strip()))


def update_api_url():
    return (os.environ.get('TISHORA_UPDATE_API') or '').strip() or UPDATE_API_URL


def update_dir():
    """Папка для скачанных обновлений (в тестах переопределяется TISHORA_UPDATE_DIR)."""
    custom = (os.environ.get('TISHORA_UPDATE_DIR') or '').strip()
    if custom:
        path = custom
    else:
        base = os.environ.get('LOCALAPPDATA') or os.environ.get('APPDATA') or os.environ.get('TEMP') or os.path.expanduser('~')
        path = os.path.join(base, 'Tishora', 'Updates')
    try:
        os.makedirs(path, exist_ok=True)
    except OSError:
        pass
    return path


def update_url_allowed(url, api_url=None):
    """Разрешаем только https на домены GitHub (и тот же origin, что у API-адреса в тестах)."""
    try:
        u = urllib.parse.urlsplit(url or '')
        host = (u.hostname or '').lower()
        port = u.port
    except Exception:
        return False
    if not host or u.username or u.password or not u.scheme:
        return False
    scheme = u.scheme.lower()
    if api_url:
        try:
            a = urllib.parse.urlsplit(api_url)
            ahost = (a.hostname or '').lower()
            aport = a.port or (443 if a.scheme == 'https' else 80)
            uport = port or (443 if scheme == 'https' else 80)
            if scheme == a.scheme.lower() and host == ahost and uport == aport:
                return True
        except Exception:
            pass
    if scheme != 'https' or port not in (None, 443):
        return False
    return host in UPDATE_ALLOWED_HOSTS or any(host.endswith(sfx) for sfx in UPDATE_ALLOWED_SUFFIXES)


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        while True:
            chunk = f.read(1024 * 256)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def looks_like_windows_exe(path):
    try:
        if os.path.getsize(path) < 1024:
            return False
        with open(path, 'rb') as f:
            return f.read(2) == b'MZ'
    except OSError:
        return False


def parse_release(data, current_version, api_url=None):
    """Данные GitHub Release -> описание доступного обновления (или None, если обновления нет)."""
    if not isinstance(data, dict):
        return None
    if data.get('draft') or data.get('prerelease'):
        return None
    tag = str(data.get('tag_name') or '').strip()
    latest = tag.lstrip('vV')
    # Старый порядок версий (v1.x, v2.0.0) — прошлые бета-выпуски, они не новее 0.1.x.
    if version_tuple(latest)[0] >= 1:
        return None
    if not is_release_version(latest) or not version_newer(latest, current_version):
        return None
    asset = None
    for a in (data.get('assets') or []):
        if isinstance(a, dict) and a.get('name') == UPDATE_ASSET_NAME:
            asset = a
            break
    if asset is None:
        return None
    url = str(asset.get('browser_download_url') or '').strip()
    if not update_url_allowed(url, api_url):
        return None
    try:
        size = int(asset.get('size') or 0)
    except Exception:
        size = 0
    if size < 0:
        size = 0
    sha = ''
    m = re.match(r'^sha256:([0-9a-fA-F]{64})$', str(asset.get('digest') or '').strip())
    if m:
        sha = m.group(1).lower()
    page = str(data.get('html_url') or '').strip()
    if not update_url_allowed(page, api_url) and not (page.startswith('https://github.com/')):
        page = UPDATE_RELEASES_URL
    return {
        'latest': latest,
        'tag': tag or ('v' + latest),
        'name': str(data.get('name') or ('Tishora ' + latest)),
        'notes': str(data.get('body') or '')[:20000],
        'publishedAt': str(data.get('published_at') or ''),
        'size': size,
        'sha256': sha,
        'url': url,
        'pageUrl': page,
    }


def swap_executable(src, target):
    """Заменить работающий target на src: переименовать старый exe в .old и скопировать новый.

    На Windows запущенный exe нельзя перезаписать, но можно переименовать — этим и пользуемся.
    """
    old = target + '.old'
    try:
        if os.path.isfile(old):
            os.remove(old)
    except OSError:
        pass
    try:
        os.rename(target, old)
    except OSError:
        return False
    try:
        shutil.copyfile(src, target)
        if os.path.getsize(target) != os.path.getsize(src):
            raise OSError('size mismatch')
    except Exception:
        try:
            os.remove(target)
        except OSError:
            pass
        try:
            os.rename(old, target)
        except OSError:
            pass
        return False
    return True


def wait_process_exit(pid, timeout=10.0):
    """Дождаться завершения процесса pid (нужно новому exe, чтобы занять тот же порт)."""
    try:
        pid = int(pid)
    except Exception:
        return
    if pid <= 0 or pid == os.getpid():
        return
    if sys.platform == 'win32':
        try:
            import ctypes
            SYNCHRONIZE = 0x00100000
            h = ctypes.windll.kernel32.OpenProcess(SYNCHRONIZE, False, pid)
            if not h:
                return  # процесс уже завершён
            ctypes.windll.kernel32.WaitForSingleObject(h, int(timeout * 1000))
            ctypes.windll.kernel32.CloseHandle(h)
            return
        except Exception:
            pass
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        time.sleep(0.1)


def child_env():
    """Окружение для запуска нового Tishora.exe из уже работающего frozen-процесса.

    PyInstaller onefile передаёт своим процессам переменные _PYI_* (путь к распакованной
    папке _MEI, уровень родителя). Если их унаследует новый exe, он решит, что он
    дочерний процесс старой копии, и не распакуется заново — поэтому убираем их.
    """
    env = os.environ.copy()
    for k in list(env):
        ku = k.upper()
        if ku.startswith('_PYI') or ku == '_MEIPASS2':
            env.pop(k, None)
    return env


def cleanup_old_exe_async():
    """Удалить <exe>.old после обновления (старый процесс мог ещё держать файл)."""
    if not getattr(sys, 'frozen', False):
        return
    old = os.path.abspath(sys.executable) + '.old'
    if not os.path.isfile(old):
        return

    def _clean():
        for _ in range(40):
            try:
                os.remove(old)
                return
            except OSError:
                time.sleep(0.5)

    threading.Thread(target=_clean, name='tishora-update-clean', daemon=True).start()


def cleanup_update_files():
    """Убрать старые скачанные обновления (старше суток), чтобы не копить файлы."""
    d = update_dir()
    try:
        names = os.listdir(d)
    except OSError:
        return
    cutoff = time.time() - 24 * 3600
    for name in names:
        low = name.lower()
        if not (low.startswith('tishora-') and (low.endswith('.exe') or low.endswith('.part'))):
            continue
        path = os.path.join(d, name)
        try:
            if os.path.getmtime(path) < cutoff:
                os.remove(path)
        except OSError:
            pass


def _update_error_text(exc):
    if isinstance(exc, urllib.error.HTTPError):
        return 'Не удалось скачать обновление (код %s). Попробуйте позже.' % exc.code
    if isinstance(exc, urllib.error.URLError) or isinstance(exc, TimeoutError) or isinstance(exc, socket.timeout):
        return 'Не удалось скачать обновление. Проверьте подключение к интернету.'
    if isinstance(exc, RuntimeError):
        return str(exc)
    return 'Не удалось скачать обновление: %s' % exc


class UpdateManager:
    """Проверка обновлений GitHub, загрузка Tishora.exe и установка с перезапуском."""

    def __init__(self, current=None, api_url=None, update_dir=None, frozen=None, port=DEFAULT_PORT, exe_path=None):
        self.current = current or APP_VERSION
        self.api_url = (api_url or '').strip() or update_api_url()
        self._dir_override = update_dir
        self.frozen = bool(getattr(sys, 'frozen', False)) if frozen is None else bool(frozen)
        self.exe_path = os.path.abspath(exe_path) if exe_path else ''
        self.port = int(port or DEFAULT_PORT)
        self._lock = threading.RLock()
        self._release = None
        self._phase = 'idle'
        self._error = ''
        self._progress = 0.0
        self._received = 0
        self._total = 0
        self._checked_at = 0.0
        self._install_started = False

    # ------------------------------------------------------------------ state
    def _dir(self):
        if self._dir_override:
            try:
                os.makedirs(self._dir_override, exist_ok=True)
            except OSError:
                pass
            return self._dir_override
        return update_dir()

    def _target_path(self, rel):
        safe = re.sub(r'[^0-9A-Za-z._-]', '_', str(rel.get('latest') or '0'))
        return os.path.join(self._dir(), 'Tishora-%s.exe' % safe)

    def snapshot(self):
        with self._lock:
            rel = self._release or {}
            phase = self._phase
            return {
                'ok': True,
                'phase': phase,
                'current': self.current,
                'latest': rel.get('latest', ''),
                'tag': rel.get('tag', ''),
                'name': rel.get('name', ''),
                'notes': rel.get('notes', ''),
                'publishedAt': rel.get('publishedAt', ''),
                'size': int(rel.get('size') or 0),
                'sha256': rel.get('sha256', ''),
                'url': rel.get('url', ''),
                'pageUrl': rel.get('pageUrl', UPDATE_RELEASES_URL),
                'progress': round(float(self._progress), 4),
                'received': int(self._received),
                'total': int(self._total or rel.get('size') or 0),
                'error': self._error if phase == 'error' else '',
                'canInstall': bool(self.frozen and phase == 'ready' and rel and not self._install_started),
                'frozen': bool(self.frozen),
            }

    # ------------------------------------------------------------------ check
    def check(self, force=False):
        with self._lock:
            if self._phase in ('downloading', 'ready', 'installing'):
                return self.snapshot()
            now = time.monotonic()
            if not force and self._checked_at and (now - self._checked_at) < UPDATE_CACHE_SECONDS:
                return self.snapshot()
            prev_phase = self._phase
            if force:
                self._phase = 'checking'
        release, error = self._fetch_release()
        with self._lock:
            self._checked_at = time.monotonic()
            if error:
                if prev_phase in ('available', 'ready') and self._release:
                    self._phase = prev_phase
                else:
                    self._phase = 'error'
                    self._error = error
                return self.snapshot()
            self._error = ''
            if release:
                self._release = release
                self._phase = 'available'
                self._progress = 0.0
                self._received = 0
                self._total = int(release.get('size') or 0)
                path = self._target_path(release)
                if os.path.isfile(path):
                    if not self._verify_file(path, release):
                        self._phase = 'ready'
                        self._progress = 1.0
                        self._received = os.path.getsize(path)
                    else:
                        try:
                            os.remove(path)
                        except OSError:
                            pass
            else:
                self._release = None
                self._phase = 'uptodate'
                self._progress = 0.0
                self._received = 0
                self._total = 0
            return self.snapshot()

    def _fetch_release(self):
        url = self.api_url
        try:
            req = urllib.request.Request(url, headers={
                'User-Agent': 'Tishora/%s (%s)' % (self.current, APP_BUILD),
                'Accept': 'application/vnd.github+json',
                'X-GitHub-Api-Version': '2022-11-28',
            }, method='GET')
            with urllib.request.urlopen(req, timeout=12) as r:
                if not update_url_allowed(r.geturl(), url):
                    return None, 'Адрес проверки обновлений отклонён'
                raw = r.read(UPDATE_MAX_API_BYTES + 1)
        except urllib.error.HTTPError as exc:
            if exc.code == 404:
                return None, ''
            if exc.code in (403, 429):
                return None, 'GitHub временно ограничил проверку обновлений. Попробуйте позже.'
            return None, 'GitHub ответил ошибкой %s. Попробуйте позже.' % exc.code
        except Exception:
            return None, 'Не удалось связаться с GitHub. Проверьте подключение к интернету.'
        if len(raw) > UPDATE_MAX_API_BYTES:
            return None, 'GitHub вернул слишком большой ответ'
        try:
            data = json.loads(raw.decode('utf-8', 'replace'))
        except Exception:
            return None, 'GitHub вернул неожиданный ответ'
        return parse_release(data, self.current, url), ''

    def _verify_file(self, path, rel):
        try:
            if not os.path.isfile(path):
                return 'Файл обновления не найден'
            size = os.path.getsize(path)
        except OSError:
            return 'Файл обновления не найден'
        if rel.get('size') and size != int(rel['size']):
            return 'Размер файла обновления не совпадает'
        if rel.get('sha256') and file_sha256(path) != str(rel['sha256']).lower():
            return 'Контрольная сумма файла обновления не совпадает'
        if not looks_like_windows_exe(path):
            return 'Файл обновления не похож на приложение Windows'
        return ''

    # ------------------------------------------------------------------ download
    def start_download(self):
        with self._lock:
            if self._phase in ('downloading', 'installing'):
                return self.snapshot()
            rel = self._release
            if not rel:
                return self.snapshot()
            if self._phase == 'ready':
                if not self._verify_file(self._target_path(rel), rel):
                    return self.snapshot()
                try:
                    os.remove(self._target_path(rel))
                except OSError:
                    pass
            if not update_url_allowed(rel.get('url'), self.api_url):
                self._phase = 'error'
                self._error = 'Ссылка на обновление отклонена'
                return self.snapshot()
            self._phase = 'downloading'
            self._error = ''
            self._progress = 0.0
            self._received = 0
            self._total = int(rel.get('size') or 0)
            threading.Thread(target=self._download_worker, args=(dict(rel),), name='tishora-update-dl', daemon=True).start()
            return self.snapshot()

    def _download_worker(self, rel):
        dest = self._target_path(rel)
        part = dest + '.part'
        try:
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            req = urllib.request.Request(rel['url'], headers={
                'User-Agent': 'Tishora/%s (%s)' % (self.current, APP_BUILD),
                'Accept': 'application/octet-stream',
            }, method='GET')
            expect = int(rel.get('size') or 0)
            with urllib.request.urlopen(req, timeout=30) as r:
                if not update_url_allowed(r.geturl(), self.api_url):
                    raise RuntimeError('Ссылка на обновление отклонена')
                clen = str(r.headers.get('Content-Length') or '').strip()
                if clen.isdigit():
                    clen_n = int(clen)
                    if expect and clen_n != expect:
                        raise RuntimeError('Размер файла обновления на сервере не совпадает')
                    if not expect:
                        expect = clen_n
                with self._lock:
                    self._total = expect
                got = 0
                with open(part, 'wb') as f:
                    while True:
                        chunk = r.read(64 * 1024)
                        if not chunk:
                            break
                        f.write(chunk)
                        got += len(chunk)
                        if expect and got > expect:
                            raise RuntimeError('Файл обновления больше ожидаемого')
                        with self._lock:
                            self._received = got
                            self._progress = (got / expect) if expect else 0.0
            check = dict(rel)
            if not check.get('size') and expect:
                check['size'] = expect
            err = self._verify_file(part, check)
            if err:
                raise RuntimeError(err)
            if os.path.isfile(dest):
                os.remove(dest)
            os.replace(part, dest)
            with self._lock:
                self._received = os.path.getsize(dest)
                self._total = self._received
                self._progress = 1.0
                self._phase = 'ready'
                self._error = ''
        except Exception as exc:
            try:
                if os.path.isfile(part):
                    os.remove(part)
            except OSError:
                pass
            with self._lock:
                self._phase = 'error'
                self._error = _update_error_text(exc)
                self._progress = 0.0

    # ------------------------------------------------------------------ install
    def install(self):
        with self._lock:
            rel = self._release
            if not rel or self._phase != 'ready' or self._install_started:
                return self.snapshot()
            if not self.frozen:
                # Из исходников exe не подменяем: только скачиваем и показываем статус.
                return self.snapshot()
            path = self._target_path(rel)
            err = self._verify_file(path, rel)
            if err:
                self._phase = 'error'
                self._error = err
                return self.snapshot()
            self._install_started = True
            self._phase = 'installing'
            self._error = ''
            threading.Thread(target=self._install_worker, args=(path,), name='tishora-update-install', daemon=True).start()
            return self.snapshot()

    def _install_worker(self, src):
        time.sleep(1.0)  # даём интерфейсу показать «Перезапускаем…»
        target = self.exe_path or os.path.abspath(sys.executable)
        try:
            if not swap_executable(src, target):
                raise RuntimeError('Не удалось заменить файл приложения')
            old = target + '.old'
            args = [target, '--after-update', '--wait-pid', str(os.getpid()), '--port', str(self.port)]
            try:
                subprocess.Popen(args, close_fds=True, cwd=os.path.dirname(target) or None, env=child_env())
            except Exception:
                # откат: вернуть старый exe на место
                try:
                    os.remove(target)
                    if os.path.isfile(old):
                        os.rename(old, target)
                except OSError:
                    pass
                raise
            try:
                os.remove(src)
            except OSError:
                pass
            time.sleep(0.25)
            try:
                sys.stdout.flush()
                sys.stderr.flush()
            except Exception:
                pass
            os._exit(0)
        except Exception as exc:
            with self._lock:
                self._install_started = False
                self._phase = 'error'
                self._error = 'Не удалось запустить обновление: %s' % exc


_updater = [None]


def _arg_value(argv, name):
    for i, a in enumerate(argv):
        if a == name and i + 1 < len(argv):
            return argv[i + 1]
        if a.startswith(name + '='):
            return a.split('=', 1)[1]
    return ''


def run_apply_update(argv):
    """Запасной путь установки: скачанный exe ждёт выхода старого, заменяет его и запускает."""
    target = _arg_value(argv, '--apply-update')
    if not target:
        return 2
    target = os.path.abspath(target)
    wait_pid = _arg_value(argv, '--wait-pid')
    port = _arg_value(argv, '--port') or str(DEFAULT_PORT)
    src = os.path.abspath(sys.executable)
    if wait_pid.isdigit():
        wait_process_exit(int(wait_pid), 15.0)
    for _ in range(80):
        if swap_executable(src, target):
            try:
                subprocess.Popen([target, '--after-update', '--port', str(port)], close_fds=True, cwd=os.path.dirname(target) or None, env=child_env())
                time.sleep(0.3)
                return 0
            except Exception:
                pass
        time.sleep(0.25)
    return 1


class TishoraHandler(BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    server_version = 'Tishora/1.1'
    sys_version = ''

    def log_message(self, fmt, *args):
        if getattr(self.server, 'verbose', False):
            sys.stderr.write('[http] %s - %s\n' % (self.address_string(), fmt % args))

    # ------------------------------------------------------------------ helpers
    def _send(self, code, body=b'', ctype='text/plain; charset=utf-8', extra=None, head_only=False):
        self.send_response(code)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(len(body)))
        self.send_header('X-Content-Type-Options', 'nosniff')
        if extra:
            for k, v in extra.items():
                self.send_header(k, v)
        self.end_headers()
        if body and not head_only:
            try:
                self.wfile.write(body)
            except (ConnectionError, OSError):
                pass

    def _send_json(self, obj, code=200):
        import json
        self._send(code, json.dumps(obj, ensure_ascii=False).encode('utf-8'), 'application/json; charset=utf-8')

    # ------------------------------------------------------------------ CORS proxy
    def _proxy(self, target, head_only=False):
        """Same-origin GET proxy for music APIs that do not send CORS headers.

        Only HTTPS requests to PROXY_HOSTS are allowed. Authorization / Accept-Language
        request headers are forwarded; the upstream status and body are passed through.
        """
        import json
        import urllib.error
        denied = json.dumps({'error': 'proxy: url not allowed'}).encode('utf-8')
        try:
            u = urllib.parse.urlsplit(target or '')
            host = (u.hostname or '').lower()
            port = u.port
        except Exception:
            u, host, port = None, '', None
        allowed = host in PROXY_HOSTS or any(host == sfx[1:] or host.endswith(sfx) for sfx in PROXY_SUFFIXES)
        if not u or u.scheme != 'https' or not allowed or port not in (None, 443) or u.username or u.password:
            self._send(400, denied, 'application/json; charset=utf-8', head_only=head_only)
            return
        headers = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Tishora/1.1', 'Accept': 'application/json'}
        auth = self.headers.get('Authorization') if host in PROXY_HOSTS else None
        if auth:
            headers['Authorization'] = auth
        if host == 'api.music.yandex.net' and (u.path or '').endswith('/download-info'):
            # Как мобильный клиент: иначе Яндекс не отдаёт лучшие варианты потока (в т. ч. для Яндекс Плюса).
            headers['X-Yandex-Music-Client'] = 'YandexMusicAndroid/24023621'
        headers['Accept-Language'] = self.headers.get('Accept-Language') or 'ru'
        req = urllib.request.Request(target, headers=headers, method='GET')
        try:
            with urllib.request.urlopen(req, timeout=20) as r:
                status = r.status
                ctype = r.headers.get('Content-Type') or 'application/json; charset=utf-8'
                data = r.read(PROXY_MAX_BYTES + 1)
        except urllib.error.HTTPError as e:
            try:
                data = e.read(PROXY_MAX_BYTES)
            except Exception:
                data = b''
            try:
                ctype = e.headers.get('Content-Type') or 'application/json; charset=utf-8'
            except Exception:
                ctype = 'application/json; charset=utf-8'
            self._send(e.code, data, ctype, {'Cache-Control': 'no-store'}, head_only=head_only)
            return
        except Exception as e:
            err = json.dumps({'error': 'proxy: %s' % e}).encode('utf-8')
            self._send(502, err, 'application/json; charset=utf-8', {'Cache-Control': 'no-store'}, head_only=head_only)
            return
        if len(data) > PROXY_MAX_BYTES:
            err = json.dumps({'error': 'proxy: response too large'}).encode('utf-8')
            self._send(502, err, 'application/json; charset=utf-8', {'Cache-Control': 'no-store'}, head_only=head_only)
            return
        self._send(status, data, ctype, {'Cache-Control': 'no-store'}, head_only=head_only)

    # ------------------------------------------------------------------ Spotify test stub
    def _spotify_test(self, raw_path, parsed, head_only=False):
        """Ответы локальной заглушки Spotify для E2E-тестов входа и синхронизации."""
        query = urllib.parse.parse_qs(parsed.query)
        nf = {'Cache-Control': 'no-store'}
        if raw_path == SPOTIFY_TEST_PREFIX + '/authorize':
            state = (query.get('state') or [''])[0]
            redirect = (query.get('redirect_uri') or [''])[0]
            ok_redirect = False
            try:
                ru = urllib.parse.urlsplit(redirect)
                ok_redirect = (ru.scheme == 'http' and ru.hostname in ('127.0.0.1', 'localhost')
                               and ru.path == SPOTIFY_CALLBACK_PATH)
            except Exception:
                ok_redirect = False
            if not ok_redirect or not state:
                self._send(400, b'Bad authorize request', 'text/plain; charset=utf-8', nf, head_only=head_only)
                return True
            sep = '&' if '?' in redirect else '?'
            target = redirect + sep + urllib.parse.urlencode({'code': 'test-code', 'state': state})
            html = ('<!doctype html><html lang="ru"><meta charset="utf-8"><title>Вход в Spotify — тест Tishora</title>'
                    '<body style="font-family:Segoe UI,sans-serif;padding:40px;background:#121212;color:#f0f0f0">'
                    '<h2>Тест входа Spotify</h2><p>Перенаправление…</p><script>setTimeout(function(){'
                    'location.replace(' + json.dumps(target) + ');}, 900);</script></body></html>')
            self._send(200, html.encode('utf-8'), 'text/html; charset=utf-8', nf)
            return True
        if raw_path == SPOTIFY_TEST_PREFIX + '/api/token':
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = self.rfile.read(min(n, 8192)).decode('utf-8', 'replace') if n > 0 else ''
            except Exception:
                body = ''
            form = urllib.parse.parse_qs(body)
            grant = (form.get('grant_type') or [''])[0]
            if grant == 'authorization_code':
                code = (form.get('code') or [''])[0]
                verifier = (form.get('code_verifier') or [''])[0]
                client = (form.get('client_id') or [''])[0]
                ru = (form.get('redirect_uri') or [''])[0]
                if code != 'test-code' or not verifier or not client or SPOTIFY_CALLBACK_PATH not in ru:
                    self._send_json({'error': 'invalid_grant', 'error_description': 'test stub: bad code or verifier'}, code=400)
                    return True
                self._send_json({'access_token': SPOTIFY_TEST_TOKEN, 'token_type': 'Bearer', 'expires_in': 3600,
                                 'refresh_token': SPOTIFY_TEST_REFRESH, 'scope': 'user-read-private playlist-read-private user-library-read'})
                return True
            if grant == 'refresh_token':
                if (form.get('refresh_token') or [''])[0] != SPOTIFY_TEST_REFRESH or not (form.get('client_id') or [''])[0]:
                    self._send_json({'error': 'invalid_grant', 'error_description': 'test stub: bad refresh token'}, code=400)
                    return True
                self._send_json({'access_token': SPOTIFY_TEST_TOKEN, 'token_type': 'Bearer', 'expires_in': 3600,
                                 'refresh_token': SPOTIFY_TEST_REFRESH, 'scope': 'user-read-private playlist-read-private user-library-read'})
                return True
            self._send_json({'error': 'unsupported_grant_type'}, code=400)
            return True
        if raw_path.startswith(SPOTIFY_TEST_PREFIX + '/preview/'):
            try:
                self._send(200, _sp_test_wav(), 'audio/wav', {'Cache-Control': 'public, max-age=3600', 'Accept-Ranges': 'bytes'}, head_only=head_only)
            except Exception:
                self._send(500, b'preview error')
            return True
        if raw_path.startswith(SPOTIFY_TEST_PREFIX + '/v1/'):
            auth = (self.headers.get('Authorization') or '').strip()
            if auth != 'Bearer ' + SPOTIFY_TEST_TOKEN:
                self._send_json({'error': {'status': 401, 'message': 'Invalid access token (test stub)'}}, code=401)
                return True
            self._spotify_test_api(raw_path[len(SPOTIFY_TEST_PREFIX) + 4:], query, parsed)
            return True
        self._send(404, b'Not found')
        return True

    def _spotify_test_api(self, path, query, parsed):
        """Мини-копия Web API Spotify для тестов: /me, лайки (3 страницы), плейлисты, поиск."""
        base = _app_url[0] + SPOTIFY_TEST_PREFIX.lstrip('/') + '/v1'
        preview = _app_url[0] + SPOTIFY_TEST_PREFIX.lstrip('/') + '/preview/'

        def track(i, kind, with_preview=None):
            tid = '%s-%d' % (kind, i)
            if with_preview is None:
                with_preview = (i % 3 == 0)
            return {
                'id': tid, 'name': 'Тестовый трек %s %d' % (kind, i),
                'artists': [{'name': 'Tishora Test'}],
                'album': {'name': 'Проверка синхронизации', 'images': [], 'release_date': '2026-01-01'},
                'duration_ms': 180000,
                'preview_url': (preview + tid + '.wav') if with_preview else None,
                'external_urls': {'spotify': 'https://open.spotify.com/track/' + tid},
                'is_local': False,
            }

        def num(name, default):
            try:
                return max(0, int((query.get(name) or [default])[0]))
            except Exception:
                return default

        if path == 'me':
            self._send_json({'id': 'tishora-tester', 'display_name': 'Тестовый слушатель', 'product': 'premium', 'images': []})
            return
        if path == 'me/tracks':
            offset, limit = num('offset', 0), min(50, max(1, num('limit', 50)))
            total = 120
            items = [{'added_at': '2026-12-01T10:00:00Z', 'track': track(i, 'liked')} for i in range(offset, min(total, offset + limit))]
            nxt = (base + '/me/tracks?offset=%d&limit=%d' % (offset + limit, limit)) if offset + limit < total else None
            self._send_json({'items': items, 'total': total, 'limit': limit, 'offset': offset, 'next': nxt})
            return
        if path == 'me/playlists':
            offset, limit = num('offset', 0), min(50, max(1, num('limit', 50)))
            pls = [
                {'id': 'pl-1', 'name': 'Дорожная подборка', 'description': 'Тестовый плейлист на две страницы', 'images': [],
                 'external_urls': {'spotify': 'https://open.spotify.com/playlist/pl-1'}, 'tracks': {'total': 105}},
                {'id': 'pl-2', 'name': 'Фокус', 'description': '', 'images': [],
                 'external_urls': {'spotify': 'https://open.spotify.com/playlist/pl-2'}, 'tracks': {'total': 2}},
            ]
            self._send_json({'items': pls[offset:offset + limit], 'total': len(pls), 'limit': limit, 'offset': offset,
                             'next': (base + '/me/playlists?offset=%d&limit=%d' % (offset + limit, limit)) if offset + limit < len(pls) else None})
            return
        m = re.match(r'^playlists/([^/]+)/tracks$', path)
        if m:
            pl = m.group(1)
            offset, limit = num('offset', 0), min(100, max(1, num('limit', 100)))
            total = 105 if pl == 'pl-1' else (2 if pl == 'pl-2' else 0)
            items = [{'track': track(i, pl)} for i in range(offset, min(total, offset + limit))]
            nxt = (base + '/playlists/' + pl + '/tracks?offset=%d&limit=%d' % (offset + limit, limit)) if offset + limit < total else None
            self._send_json({'items': items, 'total': total, 'limit': limit, 'offset': offset, 'next': nxt})
            return
        if path == 'search':
            q = (query.get('q') or [''])[0]
            t1 = track(1, 'search', with_preview=True)
            t1['name'] = 'Тестовый поиск Spotify: ' + (q or 'запрос')
            t2 = track(2, 'search', with_preview=False)
            t2['name'] = 'Трек без превью'
            self._send_json({'tracks': {'items': [t1, t2], 'total': 2, 'limit': 24, 'offset': 0}})
            return
        self._send_json({'error': {'status': 404, 'message': 'Not found (test stub): ' + path}}, code=404)

    def do_POST(self):
        try:
            parsed = urllib.parse.urlsplit(self.path)
        except Exception:
            self._send(400, b'Bad request')
            return
        if (parsed.path == SPOTIFY_TEST_PREFIX + '/api/token'
                and os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test'):
            self._spotify_test(parsed.path, parsed)
            return
        self._send(404, b'Not found')

    def do_OPTIONS(self):
        self._send(204, b'', 'text/plain', {
            'Access-Control-Allow-Origin': '*',
            'Access-Control-Allow-Methods': 'GET, HEAD, OPTIONS',
            'Access-Control-Allow-Headers': 'Range, Content-Type',
        })

    def do_HEAD(self):
        self._serve(head_only=True)

    def do_GET(self):
        self._serve(head_only=False)

    # ------------------------------------------------------------------ core
    def _serve(self, head_only=False):
        try:
            parsed = urllib.parse.urlsplit(self.path)
        except Exception:
            self._send(400, b'Bad request')
            return
        raw_path = urllib.parse.unquote(parsed.path or '/')

        if raw_path == '/__tishora/ping':
            self._send_json({'app': APP_NAME, 'version': 2, 'build': APP_BUILD, 'appVersion': APP_VERSION, 'root': '', 'shell': 'frameless', 'vkLogin': True, 'spotifyLogin': True, 'spotifyTest': bool(os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test'), 'update': True, 'proxy': list(sorted(PROXY_HOSTS)), 'proxySuffixes': list(PROXY_SUFFIXES)})
            return

        # Локальные заглушки Spotify для автотестов (только при TISHORA_SPOTIFY_AUTH_URL=test):
        # страница входа с редиректом на callback, token endpoint, Web API и превью-треки.
        if raw_path.startswith(SPOTIFY_TEST_PREFIX):
            if os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test':
                if self._spotify_test(raw_path, parsed, head_only=head_only):
                    return
            self._send(404, b'Not found')
            return

        # Колбэк входа Spotify в Tishora.exe: встроенное окно входа приходит сюда с ?code=…&state=…,
        # оболочка читает адрес окна и сразу его закрывает. Страница нарочно без скриптов,
        # чтобы код не забрал кто-то, кроме основного окна Tishora.
        if raw_path == SPOTIFY_CALLBACK_PATH:
            import html as _html
            q = urllib.parse.parse_qs(parsed.query)
            err = (q.get('error') or [''])[0]
            msg = ('Не удалось войти в Spotify. Закройте это окно и попробуйте ещё раз.' if err
                   else 'Вход выполнен. Это окно сейчас закроется.')
            page = ('<!doctype html><html lang="ru"><meta charset="utf-8"><title>Вход в Spotify — Tishora</title>'
                    '<body style="font-family:Segoe UI,sans-serif;padding:40px;background:#121212;color:#f0f0f0">'
                    '<h2>' + _html.escape(msg) + '</h2></body></html>')
            self._send(200, page.encode('utf-8'), 'text/html; charset=utf-8', {'Cache-Control': 'no-store'}, head_only=head_only)
            return

        # Локальная заглушка страницы входа VK для автотестов (только при TISHORA_VK_AUTH_URL=test).
        if raw_path == '/__tishora/vk-test' or raw_path.startswith('/__tishora/vk-test/'):
            if os.environ.get('TISHORA_VK_AUTH_URL', '').strip():
                if raw_path.startswith('/__tishora/vk-test/'):
                    html = '<!doctype html><html lang="ru"><meta charset="utf-8"><title>VK вход</title><body>Готово</body></html>'
                else:
                    html = ('<!doctype html><html lang="ru"><meta charset="utf-8"><title>VK вход — тест Tishora</title>'
                            '<body style="font-family:Segoe UI,sans-serif;padding:40px;background:#f5f6f8;color:#222">'
                            '<h2>Тест входа VK</h2><p>Перенаправление…</p><script>setTimeout(function(){'
                            "location.replace('/__tishora/vk-test/done#access_token=" + VK_TEST_TOKEN + "&expires_in=0&user_id=777');"
                            '}, 2200);</script></body></html>')
                self._send(200, html.encode('utf-8'), 'text/html; charset=utf-8', {'Cache-Control': 'no-store'})
                return
            self._send(404, b'Not found')
            return

        if raw_path == '/__tishora/proxy':
            query = urllib.parse.parse_qs(parsed.query)
            self._proxy((query.get('url') or [''])[0], head_only=head_only)
            return

        if raw_path in ('', '/'):
            raw_path = '/index.html'

        rel = posixpath.normpath(raw_path).lstrip('/')
        if rel.startswith('..') or '\x00' in rel:
            self._send(403, b'Forbidden')
            return
        parts = [p for p in rel.split('/') if p not in ('', '.')]
        full = os.path.abspath(os.path.join(APP_DIR, *parts))
        if not (full == APP_DIR or full.startswith(APP_DIR + os.sep)):
            self._send(403, b'Forbidden')
            return
        if not os.path.isfile(full):
            self._send(404, b'Not found', 'text/plain; charset=utf-8', head_only=head_only)
            return

        ext = os.path.splitext(full)[1].lower()
        ctype = MIME.get(ext) or 'application/octet-stream'
        try:
            total = os.path.getsize(full)
        except OSError:
            self._send(404, b'Not found')
            return

        is_media = ext in ('.mp3', '.wav', '.ogg', '.flac', '.m4a', '.mp4', '.webm')
        # Картинки, шрифты и код всегда перепроверяем: иначе после обновления exe WebView2
        # показывает старый логотип из кэша (одинаковый URL и max-age=86400).
        cache = 'public, max-age=86400' if is_media else 'no-cache'
        base_headers = {
            'Accept-Ranges': 'bytes',
            'Cache-Control': cache,
            'Access-Control-Allow-Origin': '*',
        }

        rng = self.headers.get('Range')
        start, end = 0, total - 1
        partial = False
        if rng and total > 0:
            m = None
            try:
                import re
                m = re.match(r'^\s*bytes\s*=\s*(\d*)\s*-\s*(\d*)\s*(?:,.*)?$', rng)
            except Exception:
                m = None
            if m and (m.group(1) or m.group(2)):
                if m.group(1) == '':
                    # suffix range: last N bytes
                    n = int(m.group(2))
                    if n <= 0:
                        self._send(416, b'', ctype, {'Content-Range': 'bytes */%d' % total})
                        return
                    start = max(0, total - n)
                    end = total - 1
                else:
                    start = int(m.group(1))
                    end = int(m.group(2)) if m.group(2) != '' else total - 1
                if start > end or start >= total:
                    self._send(416, b'', ctype, {'Content-Range': 'bytes */%d' % total, 'Accept-Ranges': 'bytes'})
                    return
                end = min(end, total - 1)
                partial = True
            # malformed Range header -> ignore and serve full content (per RFC 7233)

        length = (end - start + 1) if total > 0 else 0
        if partial:
            self.send_response(206)
            base_headers['Content-Range'] = 'bytes %d-%d/%d' % (start, end, total)
        else:
            self.send_response(200)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(length))
        for k, v in base_headers.items():
            self.send_header(k, v)
        self.end_headers()
        if head_only or length <= 0:
            return

        try:
            with open(full, 'rb') as f:
                f.seek(start)
                remaining = length
                while remaining > 0:
                    chunk = f.read(min(256 * 1024, remaining))
                    if not chunk:
                        break
                    self.wfile.write(chunk)
                    remaining -= len(chunk)
        except (ConnectionError, OSError):
            # Client closed the connection early (normal when seeking audio)
            pass


class TishoraServer(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = False
    request_queue_size = 64

    def handle_error(self, request, client_address):
        """Stay quiet when browsers/WebView abort connections (normal on audio seek/close)."""
        exc = sys.exc_info()[1]
        if isinstance(exc, (ConnectionError, TimeoutError, BrokenPipeError)):
            return
        if isinstance(exc, OSError):
            code = getattr(exc, 'winerror', None) or getattr(exc, 'errno', None)
            if code in (10053, 10054, 10058, 10060, 10061, 32, 54, 104):
                return
        super().handle_error(request, client_address)


def _ping(port, timeout=0.6):
    """Return the ping info of a running Tishora server on the port, or None."""
    try:
        with urllib.request.urlopen('http://127.0.0.1:%d/__tishora/ping' % port, timeout=timeout) as r:
            import json
            data = json.loads(r.read().decode('utf-8', 'replace'))
            return data if isinstance(data, dict) and data.get('app') == APP_NAME else None
    except Exception:
        return None


def start_server(preferred=DEFAULT_PORT, allow_reuse=True):
    """Returns (server, port, reused). Tries the preferred port first (stable localStorage origin).

    An already running server is reused only when it is the same build: otherwise the new
    instance takes the next free port, so launching a fresh Tishora.exe never shows the old UI.
    allow_reuse=False needs a fresh server (after self-update: wait for the old process and
    keep the same port so localStorage / WebView2 login stays on the same origin).
    """
    candidates = [preferred] + [preferred + i for i in range(1, PORT_TRIES)]
    for port in candidates:
        if port < 1024 or port > 65535:
            continue
        try:
            srv = TishoraServer(('127.0.0.1', port), TishoraHandler)
            srv.dev = False
            srv.verbose = bool(os.environ.get('TISHORA_HTTP_LOG'))
            t = threading.Thread(target=srv.serve_forever, kwargs={'poll_interval': 0.25}, name='tishora-http', daemon=True)
            t.start()
            return srv, port, False
        except OSError:
            if allow_reuse:
                info = _ping(port)
                if info is not None and info.get('build') == APP_BUILD:
                    return None, port, True
            continue
    # last resort: random free port
    srv = TishoraServer(('127.0.0.1', 0), TishoraHandler)
    srv.dev = False
    srv.verbose = bool(os.environ.get('TISHORA_HTTP_LOG'))
    threading.Thread(target=srv.serve_forever, kwargs={'poll_interval': 0.25}, name='tishora-http', daemon=True).start()
    return srv, srv.server_address[1], False


def storage_dir():
    base = os.environ.get('APPDATA') or os.environ.get('LOCALAPPDATA') or os.path.expanduser('~')
    path = os.path.join(base, 'Tishora', 'WebView2')
    legacy = os.path.join(base, 'Novera', 'WebView2')
    try:
        empty = not os.path.isdir(path) or not os.listdir(path)
        if empty and os.path.isdir(legacy):
            import shutil
            os.makedirs(path, exist_ok=True)
            shutil.copytree(legacy, path, dirs_exist_ok=True,
                            ignore=shutil.ignore_patterns('LOCK', 'lockfile', '*.lock', 'LOG', 'LOG.old', 'CrashpadMetrics*'))
    except Exception:
        pass
    try:
        os.makedirs(path, exist_ok=True)
    except OSError:
        path = os.path.join(os.environ.get('TEMP') or os.path.expanduser('~'), 'TishoraWebView2')
        try:
            os.makedirs(path, exist_ok=True)
        except OSError:
            pass
    return path


def set_app_id():
    if sys.platform != 'win32':
        return
    try:
        import ctypes
        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('Tishora.MusicPlayer.1')
    except Exception:
        pass


def activate_existing(title=APP_NAME):
    """Bring an already running Tishora window to the front. Returns True if found."""
    if sys.platform != 'win32':
        return False
    try:
        import ctypes
        user32 = ctypes.windll.user32
        hwnd = user32.FindWindowW(None, title)
        if not hwnd:
            return False
        user32.ShowWindow(hwnd, 9)  # SW_RESTORE
        user32.SetForegroundWindow(hwnd)
        return True
    except Exception:
        return False


_vk_lock = threading.Lock()
_vk_win = [None]
_app_url = ['http://127.0.0.1:%d/' % DEFAULT_PORT]


def _vk_focus(win):
    """Bring an already open VK login window to the front."""
    try:
        form = getattr(win, 'native', None)
        if form is None:
            return
        import clr  # noqa: F401  (pythonnet уже загружен pywebview)
        from System import Action

        def _do():
            try:
                if int(form.WindowState) == 1:  # Minimized -> Normal
                    from System.Windows.Forms import FormWindowState
                    form.WindowState = FormWindowState.Normal
                form.Activate()
                form.BringToFront()
            except Exception:
                pass

        form.Invoke(Action(_do))
    except Exception:
        pass


def _vk_close_active():
    with _vk_lock:
        child = _vk_win[0]
    if child is not None:
        try:
            child.destroy()
        except Exception:
            pass


def _vk_parse_callback(url, allow_local=False):
    """Return {'ok': True, token, userId} / {'ok': False, error} when the URL is the VK redirect."""
    try:
        u = urllib.parse.urlsplit(url or '')
        host = (u.hostname or '').lower()
        if host not in VK_AUTH_HOSTS and not (allow_local and host in ('127.0.0.1', 'localhost')):
            return None

        def parse(part):
            out = {}
            for pair in (part or '').split('&'):
                if '=' in pair:
                    k, v = pair.split('=', 1)
                    out[urllib.parse.unquote(k)] = urllib.parse.unquote(v.replace('+', ' '))
            return out

        params = parse(u.fragment)
        if 'access_token' not in params and 'error' not in params:
            params = parse(u.query)
        token = (params.get('access_token') or '').strip()
        if token:
            try:
                expires = int(params.get('expires_in') or 0)
            except Exception:
                expires = 0
            return {'ok': True, 'token': token, 'userId': str(params.get('user_id') or ''), 'expiresIn': expires}
        err = (params.get('error') or '').strip()
        if err:
            if err == 'access_denied':
                return {'ok': False, 'error': 'cancelled'}
            return {'ok': False, 'error': (params.get('error_description') or err).strip()}
    except Exception:
        return None
    return None


def _vk_send_result(main_win, result):
    """Push the login result to the main page (window event tishora:vk-login)."""
    try:
        import json
        if not main_win.events.loaded.is_set():
            return
        detail = json.dumps(result, ensure_ascii=False)
        main_win.evaluate_js(
            "window.dispatchEvent(new CustomEvent('tishora:vk-login',{detail:%s}));" % detail
        )
    except Exception:
        pass


def _vk_watch(main_win, child, allow_local):
    """Wait for the VK redirect fragment (or the window being closed), then close it and report."""
    import time
    started = time.monotonic()
    result = None
    try:
        while True:
            try:
                if child.events.closed.is_set():
                    break
            except Exception:
                break
            cur = ''
            # get_current_url ждёт загрузки страницы до 20 с, а нам нельзя зависать,
            # если окно закрыли сразу после открытия: спрашиваем URL только у загруженной страницы.
            try:
                if child.events.loaded.is_set():
                    cur = child.get_current_url() or ''
            except Exception:
                cur = ''
            if cur:
                got = _vk_parse_callback(cur, allow_local=allow_local)
                if got is not None:
                    result = got
                    break
            if time.monotonic() - started > 900:
                result = {'ok': False, 'error': 'Время ожидания входа истекло'}
                break
            threading.Event().wait(0.25)
    finally:
        try:
            child.destroy()
        except Exception:
            pass
        with _vk_lock:
            if _vk_win[0] is child:
                _vk_win[0] = None
        _vk_send_result(main_win, result if result is not None else {'ok': False, 'error': 'cancelled'})


def vk_open_login(main_win):
    """Create the built-in VK login window (WebView2) and start watching it."""
    import webview
    target = os.environ.get('TISHORA_VK_AUTH_URL', '').strip()
    if target == 'test':
        target = _app_url[0] + '__tishora/vk-test'
    if not target:
        target = VK_AUTH_URL
    allow_local = (urllib.parse.urlsplit(target).hostname or '').lower() in ('127.0.0.1', 'localhost')
    child = webview.create_window(
        'Вход в VK Музыка',
        target,
        width=500,
        height=740,
        min_size=(380, 520),
        background_color='#F5F6F8',
        text_select=True,
        zoomable=False,
        confirm_close=False,
        on_top=True,
    )
    if child is None:
        raise RuntimeError('Не удалось открыть окно входа VK')
    t = threading.Thread(target=_vk_watch, args=(main_win, child, allow_local), name='tishora-vk-login', daemon=True)
    t.start()
    return child


# ---------------------------------------------------------------- Вход в Spotify (встроенное окно)
_sp_lock = threading.Lock()
_sp_win = [None]


def _sp_close_active():
    with _sp_lock:
        child = _sp_win[0]
    if child is not None:
        try:
            child.destroy()
        except Exception:
            pass


def _sp_parse_callback(url):
    """Return {'ok': True, code, state} / {'ok': False, error, errorDescription} for the Spotify redirect."""
    try:
        u = urllib.parse.urlsplit(url or '')
        host = (u.hostname or '').lower()
        if host not in ('127.0.0.1', 'localhost') or u.path != SPOTIFY_CALLBACK_PATH:
            return None
        params = urllib.parse.parse_qs(u.query)
        code = (params.get('code') or [''])[0].strip()
        state = (params.get('state') or [''])[0].strip()
        if code:
            return {'ok': True, 'code': code, 'state': state}
        err = (params.get('error') or [''])[0].strip()
        if err:
            return {'ok': False, 'error': err, 'errorDescription': (params.get('error_description') or [''])[0].strip()}
    except Exception:
        return None
    return None


def _sp_send_result(main_win, result):
    """Push the Spotify login result to the main page (window event tishora:spotify-login)."""
    try:
        if not main_win.events.loaded.is_set():
            return
        detail = json.dumps(result, ensure_ascii=False)
        main_win.evaluate_js(
            "window.dispatchEvent(new CustomEvent('tishora:spotify-login',{detail:%s}));" % detail
        )
    except Exception:
        pass


def _sp_watch(main_win, child):
    """Wait for the Spotify redirect (code/state on the loopback callback) or the window being closed."""
    import time
    started = time.monotonic()
    result = None
    try:
        while True:
            try:
                if child.events.closed.is_set():
                    break
            except Exception:
                break
            cur = ''
            try:
                if child.events.loaded.is_set():
                    cur = child.get_current_url() or ''
            except Exception:
                cur = ''
            if cur:
                got = _sp_parse_callback(cur)
                if got is not None:
                    result = got
                    break
            if time.monotonic() - started > 600:
                result = {'ok': False, 'error': 'timeout', 'errorDescription': 'Время ожидания входа истекло'}
                break
            threading.Event().wait(0.25)
    finally:
        try:
            child.destroy()
        except Exception:
            pass
        with _sp_lock:
            if _sp_win[0] is child:
                _sp_win[0] = None
        _sp_send_result(main_win, result if result is not None else {'ok': False, 'error': 'cancelled'})


def spotify_open_login(main_win, auth_url):
    """Create the built-in Spotify login window (WebView2) and start watching it."""
    import webview
    auth_url = str(auth_url or '').strip()
    target = auth_url
    if os.environ.get('TISHORA_SPOTIFY_AUTH_URL', '').strip() == 'test':
        q = urllib.parse.urlsplit(auth_url).query
        target = _app_url[0] + SPOTIFY_TEST_PREFIX.lstrip('/') + '/authorize' + (('?' + q) if q else '')
    else:
        au = urllib.parse.urlsplit(auth_url)
        if au.scheme != 'https' or (au.hostname or '').lower() != SPOTIFY_AUTH_HOST or not au.path.startswith('/authorize'):
            raise ValueError('Недопустимый адрес входа Spotify')
    child = webview.create_window(
        'Вход в Spotify',
        target,
        width=520,
        height=760,
        min_size=(380, 560),
        background_color='#121212',
        text_select=True,
        zoomable=False,
        confirm_close=False,
        on_top=True,
    )
    if child is None:
        raise RuntimeError('Не удалось открыть окно входа Spotify')
    t = threading.Thread(target=_sp_watch, args=(main_win, child), name='tishora-spotify-login', daemon=True)
    t.start()
    return child


class WindowApi:
    """JS API оболочки: управление окном без системной рамки.

    Вызывается из JS потока pywebview: все операции с WinForms-формой откладываем
    в UI-поток через Form.Invoke, иначе окно может подвиснуть.
    """
    def spotify_login(self, auth_url=''):
        """Открыть встроенное окно входа Spotify; результат придёт событием tishora:spotify-login."""
        win = _main_window[0] if _main_window else None
        if win is None:
            return {'ok': False, 'error': 'no window'}
        with _sp_lock:
            child = _sp_win[0]
            if child is not None:
                try:
                    alive = not child.events.closed.is_set()
                except Exception:
                    alive = False
                if alive:
                    _vk_focus(child)
                    return {'ok': True, 'pending': True}
                _sp_win[0] = None
            try:
                child = spotify_open_login(win, auth_url)
            except Exception as exc:
                return {'ok': False, 'error': str(exc)}
            _sp_win[0] = child
        return {'ok': True, 'pending': True}

    def vk_login(self):
        """Открыть встроенное окно входа VK; результат придёт событием tishora:vk-login."""
        win = _main_window[0] if _main_window else None
        if win is None:
            return {'ok': False, 'error': 'no window'}
        with _vk_lock:
            child = _vk_win[0]
            if child is not None:
                try:
                    alive = not child.events.closed.is_set()
                except Exception:
                    alive = False
                if alive:
                    _vk_focus(child)
                    return {'ok': True, 'pending': True}
                _vk_win[0] = None
            try:
                child = vk_open_login(win)
            except Exception as exc:
                return {'ok': False, 'error': str(exc)}
            _vk_win[0] = child
        return {'ok': True, 'pending': True}

    def update_status(self):
        mgr = _updater[0]
        return mgr.snapshot() if mgr is not None else {'ok': False, 'error': 'updater unavailable'}

    def update_check(self, force=False):
        mgr = _updater[0]
        return mgr.check(bool(force)) if mgr is not None else {'ok': False, 'error': 'updater unavailable'}

    def update_download(self):
        mgr = _updater[0]
        return mgr.start_download() if mgr is not None else {'ok': False, 'error': 'updater unavailable'}

    def update_install(self):
        mgr = _updater[0]
        return mgr.install() if mgr is not None else {'ok': False, 'error': 'updater unavailable'}

    def window_cmd(self, cmd):
        cmd = str(cmd or '').strip().lower()
        win = _main_window[0] if _main_window else None
        if win is None:
            return {'ok': False, 'error': 'no window'}
        if cmd == 'state':
            maxed, minned = _win_state(win)
            return {'ok': True, 'cmd': 'state', 'maximized': maxed, 'minimized': minned}
        form = getattr(win, 'native', None)
        try:
            if form is not None:
                import clr  # noqa: F401  (pythonnet уже загружен pywebview)
                from System import Action
                from System.Windows.Forms import FormWindowState
                if cmd == 'minimize':
                    form.Invoke(Action(lambda: setattr(form, 'WindowState', FormWindowState.Minimized)))
                elif cmd == 'maximize':
                    form.Invoke(Action(lambda: setattr(form, 'WindowState', FormWindowState.Maximized)))
                elif cmd == 'restore':
                    form.Invoke(Action(lambda: setattr(form, 'WindowState', FormWindowState.Normal)))
                elif cmd == 'toggle-maximize':
                    def _toggle():
                        if form.WindowState == FormWindowState.Maximized:
                            form.WindowState = FormWindowState.Normal
                        else:
                            form.WindowState = FormWindowState.Maximized
                    form.Invoke(Action(_toggle))
                elif cmd == 'close':
                    form.Invoke(Action(form.Close))
                else:
                    return {'ok': False, 'error': 'unknown command'}
            else:
                if cmd == 'minimize':
                    win.minimize()
                elif cmd == 'maximize':
                    win.maximize()
                elif cmd == 'restore':
                    win.restore()
                elif cmd == 'close':
                    win.destroy()
                else:
                    return {'ok': False, 'error': 'unknown command'}
            return {'ok': True, 'cmd': cmd, 'maximized': _is_maximized(win)}
        except Exception as exc:
            return {'ok': False, 'error': str(exc)}


_main_window = [None]


def _win_state(win):
    try:
        form = getattr(win, 'native', None)
        st = int(form.WindowState) if form is not None else 0
        return st == 2, st == 1
    except Exception:
        return False, False


def _is_maximized(win):
    return _win_state(win)[0]


def _push_window_state(win):
    """Tell the page whether the frameless window is maximized."""
    try:
        if not win.events.loaded.is_set():
            return
        maxed = 'true' if _is_maximized(win) else 'false'
        win.evaluate_js(
            "window.dispatchEvent(new CustomEvent('tishora:window',{detail:{maximized:%s,minimized:false}}));" % maxed
        )
    except Exception:
        pass


def window_geometry():
    """Pick a comfortable initial size, centred on the primary screen (logical px)."""
    try:
        import ctypes
        user32 = ctypes.windll.user32
        sw, sh = int(user32.GetSystemMetrics(0)), int(user32.GetSystemMetrics(1))
    except Exception:
        sw, sh = 0, 0
    if sw < 640 or sh < 480:
        return 1440, 900, None, None, (1080, 690)
    w, h = min(1440, sw - 48), min(900, sh - 92)
    x, y = max(0, (sw - w) // 2), max(0, (sh - h) // 2 - 12)
    min_w, min_h = min(1080, w), min(690, h)
    return w, h, x, y, (min_w, min_h)


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    debug = '--debug' in argv or os.environ.get('TISHORA_DEBUG') == '1'
    browser_only = '--browser' in argv
    no_window = '--no-window' in argv
    preferred = DEFAULT_PORT
    for i, a in enumerate(argv):
        if a == '--port' and i + 1 < len(argv):
            try:
                preferred = int(argv[i + 1])
            except ValueError:
                pass
        elif a.startswith('--port='):
            try:
                preferred = int(a.split('=', 1)[1])
            except ValueError:
                pass

    set_app_id()

    # Запасной путь установки обновления: запущенный из папки Updates exe заменяет старый Tishora.exe.
    if '--apply-update' in argv or any(a.startswith('--apply-update=') for a in argv):
        return run_apply_update(argv)

    after_update = '--after-update' in argv
    wait_pid = _arg_value(argv, '--wait-pid')
    if after_update and wait_pid.isdigit():
        wait_process_exit(int(wait_pid), 12.0)
    cleanup_old_exe_async()
    cleanup_update_files()
    if after_update:
        # старый WebView2 мог ещё не отпустить порт отладки и профиль
        time.sleep(0.6)

    if not os.path.isdir(APP_DIR):
        sys.stderr.write('Tishora: web assets not found at %s\n' % APP_DIR)
        try:
            import tkinter.messagebox as mb
            mb.showerror(APP_NAME, 'Не найдены файлы приложения:\n' + APP_DIR)
        except Exception:
            pass
        return 2

    srv, port, reused = start_server(preferred, allow_reuse=not after_update)
    url = 'http://127.0.0.1:%d/' % port
    _app_url[0] = url
    _updater[0] = UpdateManager(port=port)

    # Second launch while Tishora is already open: just focus the existing window.
    if reused and not no_window and not browser_only and activate_existing(APP_NAME):
        return 0

    if no_window:
        sys.stdout.write('Tishora server: %s\n' % url)
        sys.stdout.flush()
        try:
            while True:
                threading.Event().wait(1.0)
        except KeyboardInterrupt:
            pass
        return 0

    def shutdown():
        if srv is not None:
            try:
                srv.shutdown()
                srv.server_close()
            except Exception:
                pass

    if browser_only:
        webbrowser.open(url)
        if srv is None:
            return 0
        try:
            while True:
                threading.Event().wait(1.0)
        except KeyboardInterrupt:
            pass
        shutdown()
        return 0

    try:
        import webview
    except Exception as exc:
        sys.stderr.write('Tishora: pywebview unavailable (%s), opening in browser\n' % exc)
        webbrowser.open(url)
        if srv is None:
            return 0
        try:
            while True:
                threading.Event().wait(1.0)
        except KeyboardInterrupt:
            pass
        shutdown()
        return 0

    try:
        webview.settings['ALLOW_DOWNLOADS'] = True
        webview.settings['OPEN_EXTERNAL_LINKS_IN_BROWSER'] = True
        rdbg = os.environ.get('TISHORA_REMOTE_DEBUG', '').strip()
        if rdbg.isdigit():
            webview.settings['REMOTE_DEBUGGING_PORT'] = int(rdbg)
    except Exception:
        pass

    win_w, win_h, win_x, win_y, min_size = window_geometry()
    start_kwargs = {}
    if not getattr(sys, 'frozen', False):
        dev_icon = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'icon.ico')
        if os.path.isfile(dev_icon):
            start_kwargs['icon'] = dev_icon

    api = WindowApi()
    win = webview.create_window(
        APP_NAME,
        url,
        width=win_w,
        height=win_h,
        x=win_x,
        y=win_y,
        min_size=min_size,
        background_color='#0B0C0E',
        text_select=True,
        zoomable=False,
        confirm_close=False,
        frameless=True,
        easy_drag=False,
        js_api=api,
    )
    _main_window[0] = win
    try:
        win.events.loaded += lambda: _push_window_state(win)
        win.events.resized += lambda *a: _push_window_state(win)
        win.events.maximized += lambda: _push_window_state(win)
        win.events.restored += lambda: _push_window_state(win)
        win.events.closed += lambda: (_vk_close_active(), _sp_close_active())
    except Exception:
        pass

    try:
        webview.start(
            gui='edgechromium',
            debug=debug,
            private_mode=False,
            storage_path=storage_dir(),
            **start_kwargs
        )
    except Exception as exc:
        sys.stderr.write('Tishora: native window failed (%s), falling back to browser\n' % exc)
        webbrowser.open(url)
        if srv is not None:
            try:
                while True:
                    threading.Event().wait(1.0)
            except KeyboardInterrupt:
                pass
    finally:
        shutdown()
    return 0


if __name__ == '__main__':
    sys.exit(main())
