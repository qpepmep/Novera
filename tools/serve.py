# -*- coding: utf-8 -*-
"""Локальный статический сервер для разработки веб-версии и сайта Tishora.

Использование:
    python tools/serve.py            # docs/ на http://127.0.0.1:4173/
    python tools/serve.py docs 8080

Умеет HTTP Range (перемотка аудио работает как в launcher.py), но не содержит
встроенного CORS-прокси и /__tishora/ping — поэтому сценарии uitest.py с подменой
API (oauth, vk) проверяют веб-путь, а не оболочку.
"""
import os
import posixpath
import re
import sys
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

MIME = {
    '.html': 'text/html; charset=utf-8',
    '.css': 'text/css; charset=utf-8',
    '.js': 'application/javascript; charset=utf-8',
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
    '.mp4': 'video/mp4',
    '.webm': 'video/webm',
    '.txt': 'text/plain; charset=utf-8',
    '.xml': 'application/xml; charset=utf-8',
}


class QuietHandler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass

    def do_HEAD(self):
        self._serve(head_only=True)

    def do_GET(self):
        self._serve(head_only=False)

    def _serve(self, head_only=False):
        try:
            raw_path = urllib.parse.unquote(urllib.parse.urlsplit(self.path).path or '/')
        except Exception:
            self._send(400, b'Bad request')
            return
        if raw_path.endswith('/'):
            raw_path += 'index.html'
        rel = posixpath.normpath(raw_path).lstrip('/')
        root = self.server.root
        full = os.path.abspath(os.path.join(root, *[p for p in rel.split('/') if p not in ('', '.')]))
        if '\x00' in rel or not (full == root or full.startswith(root + os.sep)) or not os.path.isfile(full):
            self._send(404, b'Not found', 'text/plain; charset=utf-8', head_only=head_only)
            return

        ext = os.path.splitext(full)[1].lower()
        ctype = MIME.get(ext) or 'application/octet-stream'
        try:
            total = os.path.getsize(full)
        except OSError:
            self._send(404, b'Not found')
            return

        rng = self.headers.get('Range')
        start, end, partial = 0, total - 1, False
        if rng and total > 0:
            m = re.match(r'^\s*bytes\s*=\s*(\d*)\s*-\s*(\d*)\s*(?:,.*)?$', rng)
            if m and (m.group(1) or m.group(2)):
                if m.group(1) == '':
                    n = int(m.group(2))
                    if n <= 0:
                        self._send(416, b'', ctype, {'Content-Range': 'bytes */%d' % total})
                        return
                    start = max(0, total - n)
                else:
                    start = int(m.group(1))
                    end = int(m.group(2)) if m.group(2) != '' else total - 1
                if start > end or start >= total:
                    self._send(416, b'', ctype, {'Content-Range': 'bytes */%d' % total, 'Accept-Ranges': 'bytes'})
                    return
                end = min(end, total - 1)
                partial = True

        length = (end - start + 1) if total > 0 else 0
        self.send_response(206 if partial else 200)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(length))
        self.send_header('Accept-Ranges', 'bytes')
        self.send_header('Cache-Control', 'no-cache' if ext in ('.html', '.js', '.css', '.json') else 'public, max-age=300')
        if partial:
            self.send_header('Content-Range', 'bytes %d-%d/%d' % (start, end, total))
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
            pass

    def _send(self, code, body, ctype='text/plain; charset=utf-8', extra=None, head_only=False):
        self.send_response(code)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(len(body)))
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self.end_headers()
        if body and not head_only:
            try:
                self.wfile.write(body)
            except (ConnectionError, OSError):
                pass


class DevServer(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True

    def handle_error(self, request, client_address):
        exc = sys.exc_info()[1]
        if isinstance(exc, (ConnectionError, TimeoutError, BrokenPipeError, OSError)):
            return
        super().handle_error(request, client_address)


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else 'docs'
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 4173
    srv = DevServer(('127.0.0.1', port), QuietHandler)
    srv.root = os.path.abspath(root)
    print('Tishora dev server: http://127.0.0.1:%d/ (%s)' % (port, srv.root), flush=True)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == '__main__':
    main()
