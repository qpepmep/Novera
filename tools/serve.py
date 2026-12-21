# -*- coding: utf-8 -*-
"""Локальный статический сервер для разработки веб-версии Novera.

Использование:
    python tools/serve.py            # docs/ на http://127.0.0.1:4173/
    python tools/serve.py docs 8080

Логи запросов отключены, чтобы сервер не блокировался при перенаправленном выводе.
Для полноценной проверки (встроенный CORS-прокси, HTTP Range для аудио, окно WebView2)
запускайте само приложение: python launcher.py
"""
import functools
import os
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else 'docs'
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 4173
    handler = functools.partial(QuietHandler, directory=root)
    srv = ThreadingHTTPServer(('127.0.0.1', port), handler)
    print('Novera dev server: http://127.0.0.1:%d/ (%s)' % (port, os.path.abspath(root)), flush=True)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == '__main__':
    main()
