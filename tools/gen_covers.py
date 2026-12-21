# -*- coding: utf-8 -*-
"""Generates procedural SVG album covers, the logo and the app icon for Novera."""
import os, random, math

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.normpath(os.path.join(HERE, '..', 'docs'))
OUT = os.path.join(APP, 'assets', 'covers')
os.makedirs(OUT, exist_ok=True)
W = 800

GRAIN = ('<filter id="grain" x="0" y="0" width="100%" height="100%">'
         '<feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" stitchTiles="stitch"/>'
         '<feColorMatrix type="saturate" values="0"/></filter>')


def svg(body, defs=''):
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 800" width="800" height="800">'
            f'<defs>{GRAIN}{defs}</defs>{body}'
            '<rect width="800" height="800" filter="url(#grain)" opacity="0.07" style="mix-blend-mode:overlay"/>'
            '</svg>')


def stars(n, seed, ymin=0, ymax=560, rmin=0.6, rmax=2.0, color='#ffffff'):
    rnd = random.Random(seed)
    out = []
    for _ in range(n):
        x, y = rnd.uniform(0, W), rnd.uniform(ymin, ymax)
        r = rnd.uniform(rmin, rmax) * rnd.choice([1, 1, 1, 1.7])
        o = rnd.uniform(0.2, 0.9)
        out.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.2f}" fill="{color}" opacity="{o:.2f}"/>')
    return ''.join(out)


# ---------------------------------------------------------------- AURORA
def cover_aurora():
    defs = '''
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#020617"/><stop offset=".55" stop-color="#051a2e"/><stop offset="1" stop-color="#0a1f3d"/>
    </linearGradient>
    <linearGradient id="a1" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#22ffd0" stop-opacity="0"/><stop offset=".35" stop-color="#2ef2c0"/><stop offset=".7" stop-color="#4f8bff"/><stop offset="1" stop-color="#8b5cf6" stop-opacity=".1"/>
    </linearGradient>
    <linearGradient id="a2" x1="1" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#8b5cf6" stop-opacity="0"/><stop offset=".4" stop-color="#a855f7"/><stop offset=".75" stop-color="#22d3ee"/><stop offset="1" stop-color="#22d3ee" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="a3" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#5eead4" stop-opacity="0"/><stop offset=".5" stop-color="#a7f3d0"/><stop offset="1" stop-color="#818cf8" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="mtn" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0d2540"/><stop offset="1" stop-color="#050d1c"/></linearGradient>
    <linearGradient id="lake" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0a2a3f"/><stop offset=".5" stop-color="#071626"/><stop offset="1" stop-color="#03070f"/></linearGradient>
    <filter id="soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="26"/></filter>
    <filter id="soft2" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="7"/></filter>
    <filter id="refl" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="18"/></filter>
    '''
    b = ['<rect width="800" height="800" fill="url(#sky)"/>']
    b.append(stars(140, 11, 0, 540))
    # aurora glow ribbons
    b.append('<g filter="url(#soft)" opacity=".85">'
             '<path d="M-80 360 C 120 90 280 470 470 190 S 740 130 880 300 L 880 470 C 720 330 560 560 390 420 S 130 330 -80 520 Z" fill="url(#a1)"/>'
             '<path d="M-60 240 C 160 60 300 360 520 130 S 760 210 880 120 L 880 300 C 700 260 560 430 380 300 S 120 250 -60 400 Z" fill="url(#a2)" opacity=".8"/>'
             '</g>')
    # vertical curtains
    rnd = random.Random(5)
    curtains = []
    for i in range(26):
        x = 60 + i * 27 + rnd.uniform(-8, 8)
        h = rnd.uniform(140, 330)
        y0 = rnd.uniform(160, 280)
        curtains.append(f'<path d="M{x:.0f} {y0:.0f} q {rnd.uniform(-30,30):.0f} {h*0.5:.0f} {rnd.uniform(-20,20):.0f} {h:.0f}" stroke="#9ef7e0" stroke-width="{rnd.uniform(1.5,4):.1f}" fill="none" opacity="{rnd.uniform(.08,.28):.2f}"/>')
    b.append('<g filter="url(#soft2)">' + ''.join(curtains) + '</g>')
    b.append('<g filter="url(#soft2)"><path d="M-40 380 C 150 160 300 440 470 230 S 720 170 840 290" stroke="url(#a3)" stroke-width="7" fill="none" opacity=".9"/>'
             '<path d="M20 300 C 180 140 320 330 500 170 S 730 200 820 150" stroke="#c4b5fd" stroke-width="3" fill="none" opacity=".55"/></g>')
    # mountains
    b.append('<path d="M0 610 L 90 560 L 160 585 L 255 500 L 330 560 L 400 530 L 470 585 L 560 520 L 640 575 L 720 540 L 800 590 L 800 660 L 0 660 Z" fill="url(#mtn)"/>')
    b.append('<path d="M255 500 L 275 522 L 262 528 L 250 518 L 240 528 Z" fill="#bfe8ff" opacity=".6"/>')
    b.append('<path d="M0 640 Q 200 610 400 640 T 800 640 L 800 800 L 0 800 Z" fill="url(#lake)"/>')
    # reflections
    b.append('<g filter="url(#refl)" opacity=".55"><ellipse cx="380" cy="700" rx="260" ry="34" fill="#2dd4bf"/><ellipse cx="520" cy="735" rx="160" ry="22" fill="#8b5cf6"/></g>')
    rnd = random.Random(8)
    for i in range(16):
        y = 655 + i * 9 + rnd.uniform(-2, 2)
        w = rnd.uniform(80, 260) * (1 - i / 26)
        x = 380 + rnd.uniform(-140, 140)
        b.append(f'<rect x="{x - w/2:.1f}" y="{y:.1f}" width="{w:.1f}" height="2" rx="1" fill="#99f6e4" opacity="{rnd.uniform(.06,.22):.2f}"/>')
    # tiny boat / light
    b.append('<circle cx="640" cy="648" r="3" fill="#fef3c7"/><circle cx="640" cy="648" r="12" fill="#fde68a" opacity=".25"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- NEON
def cover_neon():
    defs = '''
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#060220"/><stop offset=".45" stop-color="#1e0a4e"/><stop offset=".78" stop-color="#5b1370"/><stop offset="1" stop-color="#a11b6c"/>
    </linearGradient>
    <linearGradient id="sun" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fff27a"/><stop offset=".45" stop-color="#ff9d3c"/><stop offset="1" stop-color="#ff2e97"/>
    </linearGradient>
    <linearGradient id="grid" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff3df0" stop-opacity=".2"/><stop offset="1" stop-color="#ff3df0"/></linearGradient>
    <linearGradient id="ground" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#170638"/><stop offset="1" stop-color="#05010f"/></linearGradient>
    <linearGradient id="road" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a0b5e"/><stop offset="1" stop-color="#12052e"/></linearGradient>
    <radialGradient id="halo" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ff3da6" stop-opacity=".65"/><stop offset="1" stop-color="#ff3da6" stop-opacity="0"/></radialGradient>
    <mask id="sunmask"><rect x="170" y="190" width="460" height="360" fill="#fff"/>
      <rect x="170" y="368" width="460" height="9" fill="#000"/><rect x="170" y="392" width="460" height="13" fill="#000"/>
      <rect x="170" y="420" width="460" height="17" fill="#000"/><rect x="170" y="452" width="460" height="22" fill="#000"/>
      <rect x="170" y="488" width="460" height="28" fill="#000"/></mask>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="8" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <filter id="blur" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="22"/></filter>
    '''
    b = ['<rect width="800" height="800" fill="url(#sky)"/>']
    b.append(stars(110, 21, 0, 400))
    b.append('<circle cx="400" cy="400" r="330" fill="url(#halo)"/>')
    b.append('<circle cx="400" cy="390" r="230" fill="url(#sun)"/>')
    b.append('<g mask="url(#sunmask)"><circle cx="400" cy="390" r="230" fill="url(#sun)"/></g>')
    # mountains
    b.append('<path d="M0 560 L 70 505 L 135 548 L 205 470 L 280 550 L 350 555 L 440 560 L 518 510 L 590 548 L 662 485 L 735 545 L 800 520 L 800 600 L 0 600 Z" fill="#1b0740"/>')
    b.append('<path d="M0 600 L 120 565 L 240 592 L 400 570 L 560 594 L 690 562 L 800 590 L 800 800 L 0 800 Z" fill="url(#ground)"/>')
    # road
    b.append('<path d="M 320 600 L 480 600 L 700 800 L 100 800 Z" fill="url(#road)"/>')
    # grid
    g = ['<g filter="url(#glow)">']
    y = 612.0; step = 8.0
    while y < 800:
        g.append(f'<line x1="0" y1="{y:.1f}" x2="800" y2="{y:.1f}" stroke="#ff3df0" stroke-width="1.4" opacity="{min(0.9, 0.25 + (y-600)/260):.2f}"/>')
        step *= 1.33; y += step
    for i in range(-14, 15):
        x2 = 400 + i * 150
        g.append(f'<line x1="400" y1="600" x2="{x2}" y2="800" stroke="#30e8ff" stroke-width="1.3" opacity=".55"/>')
    g.append('</g>')
    b.append(''.join(g))
    # horizon glow line
    b.append('<rect x="0" y="598" width="800" height="3" fill="#ff8af5" filter="url(#glow)" opacity=".9"/>')
    # road dashes
    for i, (y, w, h) in enumerate([(618, 8, 5), (640, 12, 7), (672, 18, 10), (716, 26, 14), (770, 38, 18)]):
        b.append(f'<rect x="{400-w/2}" y="{y}" width="{w}" height="{h}" rx="2" fill="#ffe66d" opacity=".9"/>')
    # flying light specks
    rnd = random.Random(3)
    for _ in range(14):
        x, y = rnd.uniform(40, 760), rnd.uniform(520, 660)
        b.append(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rnd.uniform(1,2.4):.1f}" fill="#7df9ff" opacity="{rnd.uniform(.4,.9):.2f}"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- RAIN
def cover_rain():
    defs = '''
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#050a18"/><stop offset=".6" stop-color="#0c1830"/><stop offset="1" stop-color="#050912"/></linearGradient>
    <radialGradient id="warm" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ffb347" stop-opacity=".55"/><stop offset="1" stop-color="#ffb347" stop-opacity="0"/></radialGradient>
    <radialGradient id="cool" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#38bdf8" stop-opacity=".5"/><stop offset="1" stop-color="#38bdf8" stop-opacity="0"/></radialGradient>
    <filter id="b1" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="26"/></filter>
    <filter id="b2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9"/></filter>
    <filter id="b3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.2"/></filter>
    <linearGradient id="streak" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#dbeafe" stop-opacity="0"/><stop offset=".5" stop-color="#dbeafe" stop-opacity=".55"/><stop offset="1" stop-color="#dbeafe" stop-opacity="0"/></linearGradient>
    '''
    b = ['<rect width="800" height="800" fill="url(#bg)"/>']
    rnd = random.Random(42)
    cols = ['#ffb347', '#ff8c42', '#38bdf8', '#22d3ee', '#ff5d73', '#f472b6', '#fde68a', '#60a5fa']
    # big soft glow
    for _ in range(14):
        x, y = rnd.uniform(60, 740), rnd.uniform(80, 560)
        c = rnd.choice(cols)
        r = rnd.uniform(70, 200)
        b.append(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r:.0f}" fill="{c}" opacity="{rnd.uniform(.1,.26):.2f}" filter="url(#b1)"/>')
    # bokeh circles
    for _ in range(34):
        x, y = rnd.uniform(20, 780), rnd.uniform(40, 600)
        c = rnd.choice(cols)
        r = rnd.uniform(10, 46)
        f = rnd.choice(['b2', 'b2', 'b3'])
        op = rnd.uniform(.22, .62) if f == 'b2' else rnd.uniform(.12, .3)
        b.append(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r:.0f}" fill="{c}" opacity="{op:.2f}" filter="url(#{f})"/>')
    # neon signs abstract: blurred bars
    for _ in range(8):
        x, y = rnd.uniform(80, 620), rnd.uniform(150, 520)
        c = rnd.choice(['#ff5d73', '#38bdf8', '#ffb347', '#f472b6'])
        w, h = rnd.uniform(30, 120), rnd.uniform(6, 16)
        b.append(f'<rect x="{x:.0f}" y="{y:.0f}" width="{w:.0f}" height="{h:.0f}" rx="{h/2:.0f}" fill="{c}" opacity="{rnd.uniform(.35,.7):.2f}" filter="url(#b2)"/>')
    # dark shelf / bottom
    b.append('<rect x="0" y="640" width="800" height="160" fill="#03060d"/>')
    b.append('<rect x="0" y="638" width="800" height="4" fill="#1e3a5f" opacity=".7"/>')
    b.append('<ellipse cx="400" cy="646" rx="360" ry="10" fill="#38bdf8" opacity=".18" filter="url(#b2)"/>')
    # rain streaks
    for _ in range(150):
        x, y = rnd.uniform(0, 840), rnd.uniform(-40, 760)
        ln = rnd.uniform(30, 110)
        dx = -ln * 0.12
        b.append(f'<line x1="{x:.1f}" y1="{y:.1f}" x2="{x+dx:.1f}" y2="{y+ln:.1f}" stroke="url(#streak)" stroke-width="{rnd.uniform(.7,1.8):.1f}" opacity="{rnd.uniform(.25,.8):.2f}"/>')
    # droplets with highlight
    for _ in range(46):
        x, y = rnd.uniform(10, 790), rnd.uniform(10, 640)
        r = rnd.uniform(2.2, 7.5)
        b.append(f'<ellipse cx="{x:.1f}" cy="{y:.1f}" rx="{r:.1f}" ry="{r*1.25:.1f}" fill="#bfdbfe" opacity=".16"/>'
                 f'<ellipse cx="{x-r*0.3:.1f}" cy="{y-r*0.4:.1f}" rx="{r*0.32:.1f}" ry="{r*0.42:.1f}" fill="#ffffff" opacity=".55"/>')
    # reflection of lights on sill
    for _ in range(10):
        x = rnd.uniform(60, 740)
        c = rnd.choice(cols)
        b.append(f'<rect x="{x:.0f}" y="650" width="{rnd.uniform(16,60):.0f}" height="{rnd.uniform(30,120):.0f}" rx="12" fill="{c}" opacity=".1" filter="url(#b2)"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- SAKURA
def cover_sakura():
    defs = '''
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#150a2b"/><stop offset=".4" stop-color="#3a1245"/><stop offset=".68" stop-color="#8a2f5c"/><stop offset=".76" stop-color="#e58a8f"/><stop offset=".78" stop-color="#2b1034"/><stop offset="1" stop-color="#0e0618"/>
    </linearGradient>
    <radialGradient id="sun" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fff1e0"/><stop offset=".55" stop-color="#ffc9c0"/><stop offset="1" stop-color="#ff9aa8"/></radialGradient>
    <radialGradient id="sunglow" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ffd6c2" stop-opacity=".7"/><stop offset="1" stop-color="#ff8fa3" stop-opacity="0"/></radialGradient>
    <linearGradient id="branch" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2a1220"/><stop offset="1" stop-color="#120711"/></linearGradient>
    <linearGradient id="petal" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffe4ec"/><stop offset="1" stop-color="#ff8fb1"/></linearGradient>
    <filter id="bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="16"/></filter>
    <filter id="bl2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>
    '''
    b = ['<rect width="800" height="800" fill="url(#sky)"/>']
    b.append(stars(70, 31, 0, 300))
    b.append('<circle cx="500" cy="560" r="300" fill="url(#sunglow)"/>')
    b.append('<circle cx="500" cy="565" r="128" fill="url(#sun)"/>')
    # distant hills
    b.append('<path d="M0 618 Q 120 560 260 606 T 540 600 T 800 596 L 800 622 L 0 622 Z" fill="#1e0c2c"/>')
    b.append('<path d="M0 622 Q 150 590 330 618 T 800 610 L 800 630 L 0 630 Z" fill="#140820"/>')
    # water
    b.append('<rect x="0" y="622" width="800" height="178" fill="#12081f"/>')
    # sun reflection
    rnd = random.Random(12)
    for i in range(20):
        y = 630 + i * 8
        w = 150 - i * 5 + rnd.uniform(-30, 30)
        b.append(f'<rect x="{500 - w/2:.0f}" y="{y}" width="{w:.0f}" height="{3 + i*0.12:.1f}" rx="2" fill="#ffd0c2" opacity="{max(.04, .5 - i*0.022):.2f}"/>')
    for _ in range(16):
        x, y, w = rnd.uniform(0, 780), rnd.uniform(635, 790), rnd.uniform(30, 140)
        b.append(f'<line x1="{x:.0f}" y1="{y:.0f}" x2="{x+w:.0f}" y2="{y:.0f}" stroke="#ff9ab5" stroke-width="1.2" opacity="{rnd.uniform(.05,.2):.2f}"/>')
    # branch
    b.append('<path d="M -20 120 C 90 165 150 230 235 250 C 300 266 352 250 410 292" stroke="url(#branch)" stroke-width="15" fill="none" stroke-linecap="round"/>')
    b.append('<path d="M 150 222 C 190 290 240 330 260 400 M 238 252 C 300 222 350 200 420 190 M 300 262 C 330 320 380 350 420 420 M 100 165 C 130 110 180 80 240 70" stroke="url(#branch)" stroke-width="7" fill="none" stroke-linecap="round"/>')
    b.append('<path d="M 420 190 C 450 180 480 165 505 140 M 260 400 C 270 425 280 440 300 452 M 420 420 C 440 450 445 470 440 495" stroke="url(#branch)" stroke-width="3.5" fill="none" stroke-linecap="round"/>')

    def blossom(x, y, s, rnd, op=0.95, blur=False):
        petals = ''
        for k in range(5):
            a = k * 72 + rnd.uniform(-10, 10)
            petals += (f'<ellipse cx="0" cy="{-s*0.6:.1f}" rx="{s*0.4:.1f}" ry="{s*0.62:.1f}" '
                       f'transform="rotate({a:.0f})" fill="url(#petal)" opacity="{rnd.uniform(.78,1):.2f}"/>')
        return (f'<g transform="translate({x:.1f},{y:.1f}) rotate({rnd.uniform(0,360):.0f}) scale({rnd.uniform(.7,1.2):.2f})" opacity="{op}"'
                + (' filter="url(#bl2)"' if blur else '') + f'>{petals}<circle r="{s*0.17:.1f}" fill="#fff0f5"/><circle r="{s*0.08:.1f}" fill="#e0568a"/></g>')

    rnd = random.Random(77)
    clusters = [(90, 150), (150, 210), (215, 250), (280, 245), (350, 210), (420, 192), (490, 150), (140, 110), (215, 78), (250, 330), (265, 395), (320, 300), (390, 380), (425, 430), (440, 485), (335, 250), (110, 190), (370, 265)]
    for (cx, cy) in clusters:
        for _ in range(rnd.randint(3, 6)):
            bx = cx + rnd.uniform(-42, 42)
            by = cy + rnd.uniform(-34, 34)
            b.append(blossom(bx, by, rnd.uniform(13, 26), rnd, rnd.uniform(.7, .98), blur=rnd.random() < .22))
    # falling petals
    for _ in range(48):
        x, y = rnd.uniform(0, 800), rnd.uniform(40, 780)
        s = rnd.uniform(5, 13)
        op = rnd.uniform(.25, .85) if y > 500 else rnd.uniform(.5, .95)
        col = rnd.choice(['#ffd1dc', '#ff9eb8', '#ffe4ec', '#ffb3c8'])
        b.append(f'<ellipse cx="{x:.1f}" cy="{y:.1f}" rx="{s:.1f}" ry="{s*0.5:.1f}" fill="{col}" opacity="{op:.2f}" transform="rotate({rnd.uniform(0,180):.0f} {x:.1f} {y:.1f})"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- SPACE
def cover_space():
    defs = '''
    <radialGradient id="bg" cx=".55" cy=".42" r=".85"><stop offset="0" stop-color="#1b1454"/><stop offset=".45" stop-color="#0b0930"/><stop offset="1" stop-color="#03020c"/></radialGradient>
    <radialGradient id="planet" cx=".32" cy=".28" r=".85">
      <stop offset="0" stop-color="#a5b4fc"/><stop offset=".3" stop-color="#6366f1"/><stop offset=".62" stop-color="#312e81"/><stop offset="1" stop-color="#0a0726"/>
    </radialGradient>
    <linearGradient id="ring" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#22d3ee" stop-opacity="0"/><stop offset=".3" stop-color="#67e8f9"/><stop offset=".6" stop-color="#c4b5fd"/><stop offset=".85" stop-color="#f0abfc"/><stop offset="1" stop-color="#f0abfc" stop-opacity="0"/></linearGradient>
    <linearGradient id="ring2" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#818cf8" stop-opacity="0"/><stop offset=".5" stop-color="#a5b4fc"/><stop offset="1" stop-color="#e879f9" stop-opacity="0"/></linearGradient>
    <radialGradient id="atmo" cx=".5" cy=".5" r=".5"><stop offset=".78" stop-color="#60a5fa" stop-opacity="0"/><stop offset=".88" stop-color="#60a5fa" stop-opacity=".55"/><stop offset="1" stop-color="#60a5fa" stop-opacity="0"/></radialGradient>
    <radialGradient id="neb1" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#a855f7" stop-opacity=".55"/><stop offset="1" stop-color="#a855f7" stop-opacity="0"/></radialGradient>
    <radialGradient id="neb2" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#06b6d4" stop-opacity=".45"/><stop offset="1" stop-color="#06b6d4" stop-opacity="0"/></radialGradient>
    <radialGradient id="neb3" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ec4899" stop-opacity=".4"/><stop offset="1" stop-color="#ec4899" stop-opacity="0"/></radialGradient>
    <filter id="blur" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="30"/></filter>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <clipPath id="pclip"><circle cx="500" cy="330" r="172"/></clipPath>
    '''
    b = ['<rect width="800" height="800" fill="url(#bg)"/>']
    b.append('<ellipse cx="150" cy="200" rx="260" ry="170" fill="url(#neb1)" filter="url(#blur)"/>')
    b.append('<ellipse cx="640" cy="620" rx="280" ry="190" fill="url(#neb2)" filter="url(#blur)"/>')
    b.append('<ellipse cx="660" cy="150" rx="200" ry="140" fill="url(#neb3)" filter="url(#blur)"/>')
    b.append(stars(220, 55, 0, 800, 0.5, 2.1))
    rnd = random.Random(91)
    # bright stars with cross
    for _ in range(12):
        x, y = rnd.uniform(30, 770), rnd.uniform(30, 770)
        s = rnd.uniform(4, 10)
        b.append(f'<g transform="translate({x:.0f},{y:.0f})" opacity="{rnd.uniform(.6,.95):.2f}"><circle r="1.8" fill="#fff"/><path d="M{-s} 0 H{s} M0 {-s} V{s}" stroke="#fff" stroke-width="1" opacity=".7"/></g>')
    # ring back (upper half)
    cx, cy, rx, ry, rot = 500, 330, 310, 74, -16
    b.append(f'<g transform="rotate({rot} {cx} {cy})"><path d="M {cx-rx} {cy} A {rx} {ry} 0 0 1 {cx+rx} {cy}" fill="none" stroke="url(#ring)" stroke-width="16" opacity=".8"/>'
             f'<path d="M {cx-rx+24} {cy} A {rx-24} {ry-6} 0 0 1 {cx+rx-24} {cy}" fill="none" stroke="url(#ring2)" stroke-width="5" opacity=".7"/></g>')
    # planet
    b.append('<circle cx="500" cy="330" r="235" fill="url(#atmo)"/>')
    b.append('<circle cx="500" cy="330" r="172" fill="url(#planet)"/>')
    # bands on planet
    b.append('<g clip-path="url(#pclip)" opacity=".28">'
             '<path d="M300 290 Q 500 250 700 300 L 700 322 Q 500 280 300 318 Z" fill="#c7d2fe"/>'
             '<path d="M290 370 Q 500 340 710 384 L 710 404 Q 500 366 290 398 Z" fill="#1e1b4b"/>'
             '<path d="M320 430 Q 500 410 680 446 L 680 462 Q 500 432 320 452 Z" fill="#4338ca"/>'
             '<path d="M360 240 Q 500 214 640 248 L 640 258 Q 500 228 360 254 Z" fill="#e0e7ff"/>'
             '</g>')
    # planet terminator shadow
    b.append('<circle cx="500" cy="330" r="172" fill="url(#planet)" opacity=".35" style="mix-blend-mode:multiply"/>')
    # ring front (lower half)
    b.append(f'<g transform="rotate({rot} {cx} {cy})"><path d="M {cx-rx} {cy} A {rx} {ry} 0 0 0 {cx+rx} {cy}" fill="none" stroke="url(#ring)" stroke-width="16" filter="url(#glow)"/>'
             f'<path d="M {cx-rx+24} {cy} A {rx-24} {ry-6} 0 0 0 {cx+rx-24} {cy}" fill="none" stroke="url(#ring2)" stroke-width="5"/></g>')
    # orbit arcs
    b.append('<ellipse cx="330" cy="560" rx="360" ry="120" fill="none" stroke="#818cf8" stroke-width="1" opacity=".18" transform="rotate(-24 330 560)"/>')
    # astronaut
    b.append('<g transform="translate(212 548) rotate(-18)">'
             '<path d="M-14 20 Q -70 60 -120 36" stroke="#c7d2fe" stroke-width="1.5" fill="none" opacity=".45" stroke-dasharray="4 5"/>'
             '<rect x="-26" y="-16" width="18" height="44" rx="8" fill="#94a3b8"/>'  # backpack
             '<rect x="-18" y="-18" width="46" height="62" rx="20" fill="#e2e8f0"/>'  # body
             '<rect x="-12" y="10" width="34" height="12" rx="4" fill="#94a3b8" opacity=".6"/>'
             '<rect x="-30" y="12" width="16" height="38" rx="8" fill="#f1f5f9" transform="rotate(28 -22 14)"/>'  # arm L
             '<rect x="22" y="4" width="16" height="40" rx="8" fill="#f1f5f9" transform="rotate(-38 30 8)"/>'  # arm R
             '<rect x="-16" y="36" width="17" height="44" rx="8" fill="#e2e8f0" transform="rotate(12 -8 40)"/>'
             '<rect x="8" y="38" width="17" height="44" rx="8" fill="#cbd5e1" transform="rotate(-14 16 42)"/>'
             '<circle cx="6" cy="-38" r="30" fill="#f8fafc"/>'
             '<ellipse cx="12" cy="-38" rx="20" ry="17" fill="#0f172a"/>'
             '<path d="M-2 -46 Q 10 -54 24 -46" stroke="#67e8f9" stroke-width="3" fill="none" opacity=".85" stroke-linecap="round"/>'
             '</g>')
    b.append('<circle cx="720" cy="660" r="34" fill="#f0abfc" opacity=".85"/><circle cx="712" cy="650" r="34" fill="#0b0930" opacity=".75"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- GOLDEN
def cover_golden():
    defs = '''
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#f59e0b"/><stop offset=".35" stop-color="#fbbf24"/><stop offset=".62" stop-color="#fed7aa"/><stop offset=".8" stop-color="#fff7ed"/><stop offset="1" stop-color="#fdba74"/>
    </linearGradient>
    <radialGradient id="sun" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ffffff"/><stop offset=".3" stop-color="#fffbe6"/><stop offset=".65" stop-color="#fde68a" stop-opacity=".9"/><stop offset="1" stop-color="#fdba74" stop-opacity="0"/></radialGradient>
    <radialGradient id="flare" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".7" stop-color="#fef3c7" stop-opacity=".15"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
    <filter id="bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="10"/></filter>
    <filter id="bl2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>
    <linearGradient id="hill1" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#c2703a"/><stop offset="1" stop-color="#9a4f26"/></linearGradient>
    <linearGradient id="hill2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a4420"/><stop offset="1" stop-color="#5e2b14"/></linearGradient>
    <linearGradient id="hill3" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4a1f0f"/><stop offset="1" stop-color="#1d0a05"/></linearGradient>
    '''
    b = ['<rect width="800" height="800" fill="url(#sky)"/>']
    b.append('<circle cx="400" cy="470" r="360" fill="url(#sun)"/>')
    b.append('<circle cx="400" cy="470" r="92" fill="#fffdf2"/>')
    # clouds
    rnd = random.Random(61)
    for _ in range(9):
        x, y = rnd.uniform(0, 800), rnd.uniform(80, 330)
        w, h = rnd.uniform(120, 300), rnd.uniform(14, 34)
        b.append(f'<ellipse cx="{x:.0f}" cy="{y:.0f}" rx="{w:.0f}" ry="{h:.0f}" fill="#fff7ed" opacity="{rnd.uniform(.18,.5):.2f}" filter="url(#bl)"/>')
    # birds
    for (x, y, s) in [(210, 190, 12), (250, 170, 9), (590, 230, 11), (630, 210, 8), (560, 180, 7)]:
        b.append(f'<path d="M{x-s} {y} q {s*0.5} {-s*0.7} {s} 0 q {s*0.5} {-s*0.7} {s} 0" stroke="#7c2d12" stroke-width="2.4" fill="none" stroke-linecap="round" opacity=".7"/>')
    # hills
    b.append('<path d="M0 560 Q 140 500 300 548 T 600 540 T 800 520 L 800 800 L 0 800 Z" fill="url(#hill1)"/>')
    b.append('<path d="M0 620 Q 180 560 360 606 T 700 590 T 800 600 L 800 800 L 0 800 Z" fill="url(#hill2)"/>')
    b.append('<path d="M0 700 Q 160 640 340 690 T 660 670 T 800 690 L 800 800 L 0 800 Z" fill="url(#hill3)"/>')
    # lens flare
    for (fx, fy, r, op) in [(330, 520, 26, .5), (290, 560, 44, .3), (240, 610, 16, .45), (480, 430, 30, .35), (540, 390, 62, .18)]:
        b.append(f'<circle cx="{fx}" cy="{fy}" r="{r}" fill="url(#flare)" opacity="{op}"/>')
    b.append('<ellipse cx="400" cy="470" rx="300" ry="10" fill="#fff" opacity=".45" filter="url(#bl)" transform="rotate(-12 400 470)"/>')
    # meadow stems & flowers
    rnd = random.Random(8)
    for _ in range(150):
        x = rnd.uniform(0, 800)
        y0 = rnd.uniform(690, 800)
        ln = rnd.uniform(30, 130) * ((800 - y0) / 110 + 0.6)
        bend = rnd.uniform(-26, 26)
        tipx, tipy = x + bend, y0 - ln
        col = rnd.choice(['#1c0a05', '#2a1007', '#3b170a', '#160704'])
        b.append(f'<path d="M{x:.0f} {y0:.0f} Q {x+bend*0.3:.0f} {y0-ln*0.55:.0f} {tipx:.0f} {tipy:.0f}" stroke="{col}" stroke-width="{rnd.uniform(1.4,3.2):.1f}" fill="none" stroke-linecap="round"/>')
        if rnd.random() < .62:
            c = rnd.choice(['#ffd166', '#fff3c4', '#ffb347', '#ffe8a3', '#ff9f5a'])
            r = rnd.uniform(2.5, 7.5) * ((y0 - 640) / 140)
            b.append(f'<circle cx="{tipx:.0f}" cy="{tipy:.0f}" r="{r:.1f}" fill="{c}" opacity="{rnd.uniform(.75,.98):.2f}"/>')
            for k in range(5):
                a = k * 1.256
                b.append(f'<circle cx="{tipx + math.cos(a)*r*1.25:.1f}" cy="{tipy + math.sin(a)*r*1.25:.1f}" r="{r*0.62:.1f}" fill="{c}" opacity="{rnd.uniform(.5,.85):.2f}"/>')
            b.append(f'<circle cx="{tipx:.0f}" cy="{tipy:.0f}" r="{r*0.5:.1f}" fill="#7c2d12"/>')
    # bokeh glints
    for _ in range(22):
        x, y, r = rnd.uniform(0, 800), rnd.uniform(600, 790), rnd.uniform(4, 18)
        b.append(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r:.0f}" fill="#fff7d6" opacity="{rnd.uniform(.08,.3):.2f}" filter="url(#bl2)"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- GLASS
def cover_glass():
    defs = '''
    <radialGradient id="bg" cx=".5" cy=".45" r=".8"><stop offset="0" stop-color="#0b3a3a"/><stop offset=".55" stop-color="#062225"/><stop offset="1" stop-color="#020c0f"/></radialGradient>
    <linearGradient id="p1" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#e0f2fe" stop-opacity=".85"/><stop offset=".5" stop-color="#a78bfa" stop-opacity=".65"/><stop offset="1" stop-color="#f0abfc" stop-opacity=".25"/></linearGradient>
    <linearGradient id="p2" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#6ee7b7" stop-opacity=".75"/><stop offset=".55" stop-color="#7dd3fc" stop-opacity=".6"/><stop offset="1" stop-color="#f9a8d4" stop-opacity=".3"/></linearGradient>
    <linearGradient id="p3" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fbcfe8" stop-opacity=".8"/><stop offset=".6" stop-color="#99f6e4" stop-opacity=".5"/><stop offset="1" stop-color="#c4b5fd" stop-opacity=".15"/></linearGradient>
    <linearGradient id="stem" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="#0f766e"/><stop offset="1" stop-color="#5eead4"/></linearGradient>
    <linearGradient id="beam" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#a5f3fc" stop-opacity=".35"/><stop offset="1" stop-color="#a5f3fc" stop-opacity="0"/></linearGradient>
    <radialGradient id="orb" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#5eead4" stop-opacity=".45"/><stop offset="1" stop-color="#5eead4" stop-opacity="0"/></radialGradient>
    <radialGradient id="orb2" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#c084fc" stop-opacity=".4"/><stop offset="1" stop-color="#c084fc" stop-opacity="0"/></radialGradient>
    <filter id="bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="24"/></filter>
    <filter id="bl2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="5"/></filter>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    '''
    b = ['<rect width="800" height="800" fill="url(#bg)"/>']
    b.append('<ellipse cx="200" cy="200" rx="300" ry="220" fill="url(#orb)" filter="url(#bl)"/>')
    b.append('<ellipse cx="630" cy="560" rx="300" ry="240" fill="url(#orb2)" filter="url(#bl)"/>')
    # light beams
    b.append('<path d="M -40 120 L 300 -40 L 520 800 L 120 800 Z" fill="url(#beam)" opacity=".35"/>')
    b.append('<path d="M 420 -40 L 620 -40 L 820 560 L 660 800 Z" fill="url(#beam)" opacity=".22"/>')

    def flower(cx, cy, s, rot, op=1):
        g = [f'<g transform="translate({cx} {cy}) rotate({rot}) scale({s})" opacity="{op}">']
        # stem
        g.append('<path d="M0 0 C -30 120 40 260 -10 420" stroke="url(#stem)" stroke-width="5" fill="none" stroke-linecap="round" opacity=".85"/>')
        g.append('<path d="M6 150 C 50 120 84 90 96 52 C 60 74 30 100 6 150 Z" fill="url(#p2)" opacity=".55"/>')
        g.append('<path d="M2 250 C -54 230 -86 196 -98 160 C -58 176 -28 208 2 250 Z" fill="url(#p1)" opacity=".5"/>')
        # back petals
        for k in range(6):
            g.append(f'<path d="M0 0 C -46 -60 -40 -150 0 -190 C 40 -150 46 -60 0 0 Z" fill="url(#p1)" stroke="#e0f2fe" stroke-opacity=".35" stroke-width="1.5" transform="rotate({k*60 + 30}) scale(1.05)" opacity=".55"/>')
        # front petals
        for k in range(6):
            grad = ['p2', 'p3', 'p1'][k % 3]
            g.append(f'<path d="M0 0 C -38 -46 -34 -128 0 -164 C 34 -128 38 -46 0 0 Z" fill="url(#{grad})" stroke="#f0fdff" stroke-opacity=".5" stroke-width="1.6" transform="rotate({k*60})"/>')
            g.append(f'<path d="M0 -12 C -10 -50 -8 -100 0 -140" stroke="#fff" stroke-width="1.6" fill="none" opacity=".5" stroke-linecap="round" transform="rotate({k*60})"/>')
        g.append('<circle r="20" fill="#fef9c3" opacity=".9"/><circle r="20" fill="#fde68a" opacity=".5" filter="url(#glow)"/>')
        g.append('<circle r="8" fill="#fff" opacity=".9"/>')
        g.append('</g>')
        return ''.join(g)

    b.append(flower(400, 330, 1.12, 0))
    b.append(flower(170, 470, 0.72, -24, .8))
    b.append(flower(640, 440, 0.8, 22, .85))
    # water
    b.append('<rect x="0" y="700" width="800" height="100" fill="#03161a" opacity=".85"/>')
    b.append('<ellipse cx="400" cy="712" rx="330" ry="20" fill="#5eead4" opacity=".18" filter="url(#bl)"/>')
    rnd = random.Random(4)
    for _ in range(30):
        x, y, l = rnd.uniform(20, 780), rnd.uniform(705, 790), rnd.uniform(20, 120)
        b.append(f'<line x1="{x:.0f}" y1="{y:.0f}" x2="{x+l:.0f}" y2="{y:.0f}" stroke="#99f6e4" stroke-width="1.2" opacity="{rnd.uniform(.06,.25):.2f}"/>')
    # sparkles
    for _ in range(26):
        x, y, s = rnd.uniform(20, 780), rnd.uniform(20, 690), rnd.uniform(2, 7)
        b.append(f'<path d="M{x} {y-s} L{x+s*0.28} {y-s*0.28} L{x+s} {y} L{x+s*0.28} {y+s*0.28} L{x} {y+s} L{x-s*0.28} {y+s*0.28} L{x-s} {y} L{x-s*0.28} {y-s*0.28} Z" fill="#e0fffb" opacity="{rnd.uniform(.3,.9):.2f}"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- STATIC
def cover_static():
    defs = '''
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#05060f"/><stop offset=".5" stop-color="#0d0a24"/><stop offset="1" stop-color="#070312"/></linearGradient>
    <radialGradient id="glowp" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#7c3aed" stop-opacity=".55"/><stop offset=".6" stop-color="#2563eb" stop-opacity=".2"/><stop offset="1" stop-color="#2563eb" stop-opacity="0"/></radialGradient>
    <linearGradient id="chrome" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#e0f2fe"/><stop offset=".35" stop-color="#818cf8"/><stop offset=".65" stop-color="#f0abfc"/><stop offset="1" stop-color="#38bdf8"/></linearGradient>
    <linearGradient id="chrome2" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#67e8f9"/><stop offset=".5" stop-color="#c4b5fd"/><stop offset="1" stop-color="#f472b6"/></linearGradient>
    <filter id="bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="30"/></filter>
    <filter id="bl2" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="5"/></filter>
    <pattern id="scan" width="4" height="4" patternUnits="userSpaceOnUse"><rect width="4" height="1.2" fill="#000" opacity=".55"/></pattern>
    <pattern id="grid" width="40" height="40" patternUnits="userSpaceOnUse"><path d="M40 0 H0 V40" fill="none" stroke="#3b82f6" stroke-width="1" opacity=".25"/></pattern>
    <g id="petal"><path d="M0 0 C -70 -70 -86 -196 0 -250 C 86 -196 70 -70 0 0 Z"/><path d="M0 -16 C -16 -70 -16 -150 0 -210" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="5" stroke-linecap="round"/></g>
    <g id="bloom">
      <use href="#petal" transform="rotate(0) translate(0 -16)"/>
      <use href="#petal" transform="rotate(60) translate(0 -16)"/>
      <use href="#petal" transform="rotate(120) translate(0 -16)"/>
      <use href="#petal" transform="rotate(180) translate(0 -16)"/>
      <use href="#petal" transform="rotate(240) translate(0 -16)"/>
      <use href="#petal" transform="rotate(300) translate(0 -16)"/>
    </g>
    <clipPath id="slice1"><rect x="0" y="250" width="800" height="34"/></clipPath>
    <clipPath id="slice2"><rect x="0" y="470" width="800" height="46"/></clipPath>
    <clipPath id="slice3"><rect x="0" y="150" width="800" height="18"/></clipPath>
    '''
    b = ['<rect width="800" height="800" fill="url(#bg)"/>']
    b.append('<rect width="800" height="800" fill="url(#grid)" opacity=".5"/>')
    b.append('<circle cx="400" cy="390" r="330" fill="url(#glowp)" filter="url(#bl)"/>')
    # wireframe circle
    b.append('<circle cx="400" cy="380" r="290" fill="none" stroke="#60a5fa" stroke-width="1.5" opacity=".3"/>')
    b.append('<circle cx="400" cy="380" r="300" fill="none" stroke="#f0abfc" stroke-width="2" opacity=".25" stroke-dasharray="4 18"/>')

    def bloom_group(fill, dx, blend, op, clip=None):
        cl = f' clip-path="url(#{clip})"' if clip else ''
        return (f'<g transform="translate({400+dx} 400) scale(.96) rotate({dx*0.6:.1f})"{cl} opacity="{op}" style="mix-blend-mode:{blend}" fill="{fill}">'
                '<use href="#bloom"/></g>')

    # chromatic ghosts
    for dx, fill, blend, op, clip in [(-16, '#00e5ff', 'screen', .7, None), (16, '#ff2ed1', 'screen', .7, None), (0, '#111827', 'normal', .95, None)]:
        b.append(bloom_group(fill, dx, blend, op, clip))
    # chrome main
    for clip, shift in [(None, 0), ('slice1', 22), ('slice2', -28), ('slice3', 36)]:
        cl = f' clip-path="url(#{clip})"' if clip else ''
        b.append(f'<g transform="translate({400+shift} 400) scale(.96)"{cl} fill="url(#chrome)" stroke="#e0f2fe" stroke-opacity=".35" stroke-width="2"><use href="#bloom"/></g>')
        # RGB split inside slice
        if clip:
            for dx, col in [(-14, '#00e5ff'), (14, '#ff2ed1')]:
                b.append(f'<g transform="translate({400+shift+dx} 400) scale(.96)" clip-path="url(#{clip})" fill="{col}" opacity=".45" style="mix-blend-mode:screen"><use href="#bloom"/></g>')
    # core
    b.append('<circle cx="400" cy="400" r="66" fill="url(#chrome2)"/><circle cx="400" cy="400" r="44" fill="#0b0820"/><circle cx="400" cy="400" r="26" fill="url(#chrome)"/>')
    b.append('<circle cx="400" cy="400" r="90" fill="none" stroke="#e0f2fe" stroke-width="3" opacity=".5" stroke-dasharray="2 10"/>')
    # glitch blocks
    rnd = random.Random(17)
    cols = ['#00e5ff', '#ff2ed1', '#a855f7', '#e0f2fe', '#3b82f6']
    for _ in range(46):
        x, y = rnd.uniform(0, 800), rnd.uniform(0, 800)
        w, h = rnd.uniform(8, 90), rnd.uniform(3, 14)
        b.append(f'<rect x="{x:.0f}" y="{y:.0f}" width="{w:.0f}" height="{h:.0f}" fill="{rnd.choice(cols)}" opacity="{rnd.uniform(.18,.75):.2f}"/>')
    # scanlines
    b.append('<rect width="800" height="800" fill="url(#scan)" opacity=".35"/>')
    # corner marks
    b.append('<g stroke="#67e8f9" stroke-width="2" opacity=".7" fill="none"><path d="M36 76 V36 H76"/><path d="M724 36 H764 V76"/><path d="M764 724 V764 H724"/><path d="M76 764 H36 V724"/></g>')
    b.append('<rect x="36" y="36" width="120" height="6" fill="#ff2ed1" opacity=".8"/><rect x="644" y="758" width="120" height="6" fill="#00e5ff" opacity=".8"/>')
    return svg(''.join(b), defs)


# ---------------------------------------------------------------- LOGO + ICON
LOGO = '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
<defs>
  <linearGradient id="lg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3ef0c2"/><stop offset=".5" stop-color="#38bdf8"/><stop offset="1" stop-color="#8b5cf6"/></linearGradient>
  <radialGradient id="lh" cx=".3" cy=".2" r=".8"><stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
</defs>
<rect width="64" height="64" rx="18" fill="url(#lg)"/>
<rect width="64" height="64" rx="18" fill="url(#lh)"/>
<g fill="#fff">
  <rect x="13" y="26" width="5.6" height="12" rx="2.8"/>
  <rect x="21.4" y="20" width="5.6" height="24" rx="2.8"/>
  <rect x="29.8" y="12" width="5.6" height="40" rx="2.8"/>
  <rect x="38.2" y="21" width="5.6" height="22" rx="2.8"/>
  <rect x="46.6" y="27" width="5.6" height="10" rx="2.8"/>
</g>
</svg>'''


def make_icon():
    from PIL import Image, ImageDraw, ImageFilter
    S = 256
    # gradient
    import numpy as np
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / (S - 1)
    t = np.clip((xx + yy) / 2, 0, 1)
    c0 = np.array([62, 240, 194], np.float32)
    c1 = np.array([56, 189, 248], np.float32)
    c2 = np.array([139, 92, 246], np.float32)
    t1 = np.clip(t * 2, 0, 1)[..., None]
    t2 = np.clip(t * 2 - 1, 0, 1)[..., None]
    rgb = np.where(t[..., None] < .5, c0 * (1 - t1) + c1 * t1, c1 * (1 - t2) + c2 * t2)
    img = Image.fromarray(rgb.astype('uint8'), 'RGB').convert('RGBA')
    mask = Image.new('L', (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([8, 8, S - 8, S - 8], radius=66, fill=255)
    img.putalpha(mask)
    # highlight
    hl = Image.new('RGBA', (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(hl).ellipse([-60, -90, 200, 120], fill=(255, 255, 255, 70))
    hl = hl.filter(ImageFilter.GaussianBlur(36))
    img = Image.alpha_composite(img, Image.composite(hl, Image.new('RGBA', (S, S), (0, 0, 0, 0)), mask))
    # bars
    d = ImageDraw.Draw(img)
    bars = [(52, 104, 22, 48), (86, 80, 22, 96), (120, 48, 22, 160), (154, 84, 22, 88), (188, 108, 22, 40)]
    for (x, y, w, h) in bars:
        d.rounded_rectangle([x, y, x + w, y + h], radius=11, fill=(255, 255, 255, 255))
    # subtle shadow under bars
    out = os.path.join(HERE, '..', 'icon.ico')
    img.save(out, format='ICO', sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    img.resize((256, 256), Image.LANCZOS).save(os.path.join(APP, 'assets', 'icon.png'))
    print('icon ->', os.path.normpath(out))


def main():
    covers = {
        'aurora': cover_aurora, 'neon': cover_neon, 'rain': cover_rain, 'sakura': cover_sakura,
        'space': cover_space, 'golden': cover_golden, 'glass': cover_glass, 'static': cover_static,
    }
    for name, fn in covers.items():
        path = os.path.join(OUT, name + '.svg')
        with open(path, 'w', encoding='utf-8') as f:
            f.write(fn())
        print('cover ->', path, os.path.getsize(path))
    with open(os.path.join(APP, 'assets', 'logo.svg'), 'w', encoding='utf-8') as f:
        f.write(LOGO)
    os.makedirs(os.path.join(APP, 'assets'), exist_ok=True)
    try:
        make_icon()
    except Exception as e:  # pragma: no cover
        print('icon failed:', e)


if __name__ == '__main__':
    main()
