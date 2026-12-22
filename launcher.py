# -*- coding: utf-8 -*-
"""
Novera launcher
---------------
Serves the bundled web app (docs/) on a stable local port with HTTP Range support
(needed for audio seeking), a small same-origin CORS proxy for music APIs
(/__novera/proxy?url=... — only api.music.yandex.net, api-v2.soundcloud.com,
api.spotify.com, api.vk.ru/api.vk.com and *.yandex.net for Yandex track download-info)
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
import urllib.parse
import urllib.request
import posixpath
import webbrowser
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

APP_NAME = 'Novera'
APP_BUILD = '2026.12.22.6'  # сборка оболочки: старая запущенная версия не переиспользуется новой
DEFAULT_PORT = 47317
# Вход в VK Музыку (implicit flow официального приложения «VK Музыка», client_id 6767438):
# после входа VK перенаправляет на https://oauth.vk.ru/blank.html#access_token=… — этот адрес
# и ловит окно входа. Старый client_id 6287487 VK больше не пускает через страницу входа
# («Unknown method passed [3]» на шаге ввода телефона/почты).
VK_AUTH_URL = ('https://oauth.vk.com/authorize?client_id=6767438&scope=audio%2Coffline'
               '&redirect_uri=https%3A%2F%2Foauth.vk.com%2Fblank.html&display=page&response_type=token&revoke=1')
VK_AUTH_HOSTS = {'oauth.vk.ru', 'oauth.vk.com', 'vk.com', 'm.vk.com', 'vk.ru', 'm.vk.ru'}
VK_TEST_TOKEN = 'vk1.a.mock-token'
PORT_TRIES = 40
PROXY_HOSTS = {'api.music.yandex.net', 'api-v2.soundcloud.com', 'api.spotify.com', 'api.vk.ru', 'api.vk.com'}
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


def resource_dir():
    """Folder that contains the web app (works both from source and PyInstaller onefile)."""
    if getattr(sys, 'frozen', False) and hasattr(sys, '_MEIPASS'):
        return os.path.join(sys._MEIPASS, 'docs')
    return os.path.join(os.path.dirname(os.path.abspath(__file__)), 'docs')


APP_DIR = os.path.abspath(resource_dir())


class NoveraHandler(BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    server_version = 'Novera/1.1'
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
        headers = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Novera/1.1', 'Accept': 'application/json'}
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

    # ------------------------------------------------------------------ verbs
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

        if raw_path == '/__novera/ping':
            self._send_json({'app': APP_NAME, 'version': 2, 'build': APP_BUILD, 'root': '', 'shell': 'frameless', 'vkLogin': True, 'proxy': list(sorted(PROXY_HOSTS)), 'proxySuffixes': list(PROXY_SUFFIXES)})
            return

        # Локальная заглушка страницы входа VK для автотестов (только при NOVERA_VK_AUTH_URL=test).
        if raw_path == '/__novera/vk-test' or raw_path.startswith('/__novera/vk-test/'):
            if os.environ.get('NOVERA_VK_AUTH_URL', '').strip():
                if raw_path.startswith('/__novera/vk-test/'):
                    html = '<!doctype html><html lang="ru"><meta charset="utf-8"><title>VK вход</title><body>Готово</body></html>'
                else:
                    html = ('<!doctype html><html lang="ru"><meta charset="utf-8"><title>VK вход — тест Novera</title>'
                            '<body style="font-family:Segoe UI,sans-serif;padding:40px;background:#f5f6f8;color:#222">'
                            '<h2>Тест входа VK</h2><p>Перенаправление…</p><script>setTimeout(function(){'
                            "location.replace('/__novera/vk-test/done#access_token=" + VK_TEST_TOKEN + "&expires_in=0&user_id=777');"
                            '}, 2200);</script></body></html>')
                self._send(200, html.encode('utf-8'), 'text/html; charset=utf-8', {'Cache-Control': 'no-store'})
                return
            self._send(404, b'Not found')
            return

        if raw_path == '/__novera/proxy':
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


class NoveraServer(ThreadingHTTPServer):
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
    """Return the ping info of a running Novera server on the port, or None."""
    try:
        with urllib.request.urlopen('http://127.0.0.1:%d/__novera/ping' % port, timeout=timeout) as r:
            import json
            data = json.loads(r.read().decode('utf-8', 'replace'))
            return data if isinstance(data, dict) and data.get('app') == APP_NAME else None
    except Exception:
        return None


def start_server(preferred=DEFAULT_PORT):
    """Returns (server, port, reused). Tries the preferred port first (stable localStorage origin).

    An already running server is reused only when it is the same build: otherwise the new
    instance takes the next free port, so launching a fresh Novera.exe never shows the old UI.
    """
    candidates = [preferred] + [preferred + i for i in range(1, PORT_TRIES)]
    for port in candidates:
        if port < 1024 or port > 65535:
            continue
        try:
            srv = NoveraServer(('127.0.0.1', port), NoveraHandler)
            srv.dev = False
            srv.verbose = bool(os.environ.get('NOVERA_HTTP_LOG'))
            t = threading.Thread(target=srv.serve_forever, kwargs={'poll_interval': 0.25}, name='novera-http', daemon=True)
            t.start()
            return srv, port, False
        except OSError:
            info = _ping(port)
            if info is not None and info.get('build') == APP_BUILD:
                return None, port, True
            continue
    # last resort: random free port
    srv = NoveraServer(('127.0.0.1', 0), NoveraHandler)
    srv.dev = False
    srv.verbose = bool(os.environ.get('NOVERA_HTTP_LOG'))
    threading.Thread(target=srv.serve_forever, kwargs={'poll_interval': 0.25}, name='novera-http', daemon=True).start()
    return srv, srv.server_address[1], False


def storage_dir():
    base = os.environ.get('APPDATA') or os.environ.get('LOCALAPPDATA') or os.path.expanduser('~')
    path = os.path.join(base, 'Novera', 'WebView2')
    try:
        os.makedirs(path, exist_ok=True)
    except OSError:
        path = os.path.join(os.environ.get('TEMP') or os.path.expanduser('~'), 'NoveraWebView2')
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
        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('Novera.MusicPlayer.1')
    except Exception:
        pass


def activate_existing(title=APP_NAME):
    """Bring an already running Novera window to the front. Returns True if found."""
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
    """Push the login result to the main page (window event novera:vk-login)."""
    try:
        import json
        if not main_win.events.loaded.is_set():
            return
        detail = json.dumps(result, ensure_ascii=False)
        main_win.evaluate_js(
            "window.dispatchEvent(new CustomEvent('novera:vk-login',{detail:%s}));" % detail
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
    target = os.environ.get('NOVERA_VK_AUTH_URL', '').strip()
    if target == 'test':
        target = _app_url[0] + '__novera/vk-test'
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
    t = threading.Thread(target=_vk_watch, args=(main_win, child, allow_local), name='novera-vk-login', daemon=True)
    t.start()
    return child


class WindowApi:
    """JS API оболочки: управление окном без системной рамки.

    Вызывается из JS потока pywebview: все операции с WinForms-формой откладываем
    в UI-поток через Form.Invoke, иначе окно может подвиснуть.
    """
    def vk_login(self):
        """Открыть встроенное окно входа VK; результат придёт событием novera:vk-login."""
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
            "window.dispatchEvent(new CustomEvent('novera:window',{detail:{maximized:%s,minimized:false}}));" % maxed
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
    debug = '--debug' in argv or os.environ.get('NOVERA_DEBUG') == '1'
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

    if not os.path.isdir(APP_DIR):
        sys.stderr.write('Novera: web assets not found at %s\n' % APP_DIR)
        try:
            import tkinter.messagebox as mb
            mb.showerror(APP_NAME, 'Не найдены файлы приложения:\n' + APP_DIR)
        except Exception:
            pass
        return 2

    srv, port, reused = start_server(preferred)
    url = 'http://127.0.0.1:%d/' % port
    _app_url[0] = url

    # Second launch while Novera is already open: just focus the existing window.
    if reused and not no_window and not browser_only and activate_existing(APP_NAME):
        return 0

    if no_window:
        sys.stdout.write('Novera server: %s\n' % url)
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
        sys.stderr.write('Novera: pywebview unavailable (%s), opening in browser\n' % exc)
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
        rdbg = os.environ.get('NOVERA_REMOTE_DEBUG', '').strip()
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
        win.events.closed += lambda: _vk_close_active()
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
        sys.stderr.write('Novera: native window failed (%s), falling back to browser\n' % exc)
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
