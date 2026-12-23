# -*- coding: utf-8 -*-
"""Генерация логотипов интеграций Tishora (Spotify, VK Музыка, Яндекс Музыка).

Рисует монохромные знаки из референсов в SVG (docs/assets/logo-*.svg) и PNG 256×256
(docs/assets/logo-*.png, их же встраивает нативное приложение на Rust).
Запуск: python tools/make_provider_logos.py
"""
import math
import os

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'docs', 'assets')
S = 256          # логический размер
SS = 4           # суперсэмплинг для PNG
N = S * SS


def k(v):
    """Логические координаты 256 → пиксели PNG."""
    return v * SS


def bezier(p0, p1, p2, p3, n=40):
    pts = []
    for i in range(n + 1):
        t = i / n
        u = 1 - t
        x = u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0]
        y = u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1]
        pts.append((x, y))
    return pts


def bezier_svg(p0, p1, p2, p3):
    return 'M{:.1f} {:.1f} C{:.1f} {:.1f} {:.1f} {:.1f} {:.1f} {:.1f}'.format(*(p0 + p1 + p2 + p3))


def stroke_poly(draw, pts, width, fill):
    w = k(width)
    draw.line([(k(x), k(y)) for x, y in pts], fill=fill, width=int(round(w)), joint='curve')
    r = w / 2
    for x, y in (pts[0], pts[-1]):
        draw.ellipse([k(x) - r, k(y) - r, k(x) + r, k(y) + r], fill=fill)


def save(name, img, svg):
    img = img.resize((S, S), Image.LANCZOS)
    img.save(os.path.join(OUT, name + '.png'))
    with open(os.path.join(OUT, name + '.svg'), 'w', encoding='utf-8') as f:
        f.write(svg)
    print('ok', name, os.path.getsize(os.path.join(OUT, name + '.png')), 'bytes png;',
          os.path.getsize(os.path.join(OUT, name + '.svg')), 'bytes svg')


# ------------------------------------------------------------------ Spotify
# Тёмный круг с белыми дугами (как в референсе), тонкое кольцо для контраста на тёмном фоне.
SP_ARCS = [
    ((66, 108), (104, 84), (158, 86), (196, 118), 25),
    ((76, 148), (108, 130), (150, 132), (182, 156), 21),
    ((86, 186), (110, 173), (140, 174), (166, 192), 18),
]


def spotify():
    img = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.ellipse([k(10), k(10), k(246), k(246)], fill=(11, 13, 12, 255))
    # кольцо
    ring = (58, 62, 68, 255)
    d.ellipse([k(10), k(10), k(246), k(246)], outline=ring, width=int(k(5)))
    ar = []
    for p0, p1, p2, p3, wdt in SP_ARCS:
        pts = bezier(p0, p1, p2, p3)
        stroke_poly(d, pts, wdt, (255, 255, 255, 255))
        ar.append((bezier_svg(p0, p1, p2, p3), wdt))
    paths = ''.join(
        '  <path d="{}" fill="none" stroke="#fff" stroke-width="{}" stroke-linecap="round"/>\n'.format(d_, w_)
        for d_, w_ in ar)
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Spotify">\n'
           '  <circle cx="128" cy="128" r="118" fill="#0b0d0c"/>\n'
           '  <circle cx="128" cy="128" r="118" fill="none" stroke="#3a3e44" stroke-width="5"/>\n'
           + paths + '</svg>\n')
    save('logo-spotify', img, svg)


# ------------------------------------------------------------------ VK Музыка
VK_BARS = [(34, 120, 22, 50), (72, 112, 22, 64), (114, 90, 24, 88), (154, 76, 28, 104), (196, 106, 24, 62)]
VK_WAVE = 'M0 0 H256 V88 C222 98 190 68 142 50 C94 32 52 78 0 94 Z'


def vk():
    img = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([k(8), k(8), k(248), k(248)], radius=k(40), fill=(11, 13, 12, 255))
    # волна сверху (серый полумесяц)
    pts = [(0, 0), (256, 0), (256, 88)]
    # кубические сегменты волны: (p0,p1,p2,p3) — в обратную сторону от правого края к левому
    seg1 = bezier((256, 88), (222, 98), (190, 68), (142, 50))
    seg2 = bezier((142, 50), (94, 32), (52, 78), (0, 94))
    pts += seg1 + seg2
    # ограничим волну скруглённым квадратом через маску
    wave = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    wd = ImageDraw.Draw(wave)
    wd.polygon([(k(x), k(y)) for x, y in pts], fill=(78, 82, 86, 255))
    mask = Image.new('L', (N, N), 0)
    ImageDraw.Draw(mask).rounded_rectangle([k(8), k(8), k(248), k(248)], radius=k(40), fill=255)
    img.paste(wave, (0, 0), Image.composite(wave.split()[3], Image.new('L', (N, N), 0), mask))
    d = ImageDraw.Draw(img)
    # тонкая обводка
    d.rounded_rectangle([k(8), k(8), k(248), k(248)], radius=k(40), outline=(48, 52, 58, 255), width=int(k(5)))
    for x, y, w, h in VK_BARS:
        d.rounded_rectangle([k(x), k(y), k(x + w), k(y + h)], radius=k(w / 2), fill=(255, 255, 255, 255))
    bars = ''.join('  <rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#fff"/>\n'.format(x, y, w, h, w / 2)
                   for x, y, w, h in VK_BARS)
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="VK Музыка">\n'
           '  <defs><clipPath id="vkclip"><rect x="8" y="8" width="240" height="240" rx="40"/></clipPath></defs>\n'
           '  <g clip-path="url(#vkclip)">\n'
           '    <rect x="8" y="8" width="240" height="240" fill="#0b0d0c"/>\n'
           '    <path d="' + VK_WAVE + '" fill="#4e5256"/>\n'
           '  </g>\n'
           '  <rect x="8" y="8" width="240" height="240" rx="40" fill="none" stroke="#30343a" stroke-width="5"/>\n'
           + bars + '</svg>\n')
    save('logo-vk', img, svg)


# ------------------------------------------------------------------ Яндекс Музыка
def star_points():
    cx, cy = 128.0, 124.0
    tips = [(-172, 112), (-142, 92), (-112, 80), (-84, 104), (-56, 82), (-28, 70),
            (2, 88), (30, 76), (58, 92), (86, 102), (112, 118), (138, 86)]
    inner = 30.0
    pts = []
    n = len(tips)
    for i, (deg, r) in enumerate(tips):
        a = math.radians(deg)
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
        a2 = math.radians((deg + tips[(i + 1) % n][0] + (360 if i + 1 == n else 0)) / 2)
        pts.append((cx + inner * math.cos(a2), cy + inner * math.sin(a2)))
    return pts


def yandex():
    pts = star_points()
    img = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([k(8), k(8), k(248), k(248)], radius=k(46), fill=(11, 13, 12, 255))
    d.rounded_rectangle([k(8), k(8), k(248), k(248)], radius=k(46), outline=(48, 52, 58, 255), width=int(k(5)))
    d.polygon([(k(x), k(y)) for x, y in pts], fill=(255, 255, 255, 255))
    poly = ' '.join('{:.1f},{:.1f}'.format(x, y) for x, y in pts)
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Яндекс Музыка">\n'
           '  <rect x="8" y="8" width="240" height="240" rx="46" fill="#0b0d0c"/>\n'
           '  <rect x="8" y="8" width="240" height="240" rx="46" fill="none" stroke="#30343a" stroke-width="5"/>\n'
           '  <polygon points="' + poly + '" fill="#fff"/>\n'
           '</svg>\n')
    save('logo-yandex', img, svg)


if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    spotify()
    vk()
    yandex()
