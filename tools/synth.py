# -*- coding: utf-8 -*-
"""Synthesis primitives for the Novera demo soundtrack (numpy only)."""
import math
import numpy as np

SR = 44100
TP = 2.0 * math.pi


def hz(m):
    return 440.0 * (2.0 ** ((m - 69) / 12.0))


def tarr(n):
    return np.arange(n, dtype=np.float32) / SR


def saw(freq, n, detune=0.0, harmonics=10, phase=0.0):
    t = tarr(n)
    f = freq * (2.0 ** (detune / 1200.0))
    x = TP * f * t + phase
    out = np.zeros(n, np.float32)
    for k in range(1, harmonics + 1):
        if f * k > 15000:
            break
        out += (np.sin(k * x) / k).astype(np.float32)
    return out * (2.0 / math.pi)


def square(freq, n, harmonics=9, detune=0.0, phase=0.0):
    t = tarr(n)
    f = freq * (2.0 ** (detune / 1200.0))
    x = TP * f * t + phase
    out = np.zeros(n, np.float32)
    for k in range(1, harmonics + 1, 2):
        if f * k > 15000:
            break
        out += (np.sin(k * x) / k).astype(np.float32)
    return out * (4.0 / math.pi)


def adsr(n, a=0.01, d=0.1, s=0.8, r=0.1):
    env = np.full(n, s, np.float32)
    an = min(int(a * SR), n)
    if an > 0:
        env[:an] = np.linspace(0, 1, an, dtype=np.float32)
    dn = min(int(d * SR), max(0, n - an))
    if dn > 0:
        env[an:an + dn] = np.linspace(1, s, dn, dtype=np.float32)
    rn = min(int(r * SR), n)
    if rn > 0:
        env[n - rn:] *= np.linspace(1, 0, rn, dtype=np.float32)
    return env


def fade(y, a=0.003, r=0.01):
    na = min(int(a * SR), len(y))
    nr = min(int(r * SR), len(y))
    if na:
        y[:na] *= np.linspace(0, 1, na, dtype=np.float32)
    if nr:
        y[-nr:] *= np.linspace(1, 0, nr, dtype=np.float32)
    return y


# ------------------------------------------------------------------ drums
def kick(rng, dur=0.46, f0=155.0, f1=44.0, decay=7.2, click=0.55):
    n = int(dur * SR)
    t = tarr(n)
    f = f1 + (f0 - f1) * np.exp(-t * 30.0)
    phase = TP * np.cumsum(f) / SR
    body = np.sin(phase) * np.exp(-t * decay)
    click_sig = np.exp(-t * 420) * np.sin(TP * 1900 * t) * 0.2 * click
    y = np.tanh((body + click_sig) * 1.7) / 1.15
    return fade(y.astype(np.float32), 0.001, 0.025)


def snare(rng, dur=0.3, tone=186.0, decay=15.0, noise_decay=20.0, tone_gain=0.55):
    n = int(dur * SR)
    t = tarr(n)
    nz = rng.standard_normal(n).astype(np.float32)
    nz = np.diff(nz, prepend=np.float32(0.0))
    nz *= np.exp(-t * noise_decay) * 0.5
    tn = (np.sin(TP * tone * t + 2.2 * np.sin(TP * tone * 0.5 * t)) *
          np.exp(-t * decay) * tone_gain).astype(np.float32)
    y = np.tanh((nz + tn) * 1.4) * 0.8
    return fade(y.astype(np.float32), 0.001, 0.02)


def clap(rng, dur=0.32):
    n = int(dur * SR)
    t = tarr(n)
    y = np.zeros(n, np.float32)
    for k, off in enumerate([0.0, 0.011, 0.022, 0.033]):
        s = int(off * SR)
        m = n - s
        if m <= 0:
            continue
        tt = t[:m]
        burst = rng.standard_normal(m).astype(np.float32)
        burst = np.diff(burst, prepend=np.float32(0.0))
        amp = np.exp(-tt * (140.0 if k < 3 else 24.0)) * (0.42 if k < 3 else 1.0)
        y[s:] += (burst * amp * 0.6).astype(np.float32)
    return fade(np.tanh(y * 1.4).astype(np.float32), 0.001, 0.03)


def hat(rng, dur=0.09, decay=75.0, level=0.5):
    n = int(dur * SR)
    t = tarr(n)
    nz = rng.standard_normal(n).astype(np.float32)
    nz = np.diff(nz, n=2, prepend=np.float32([0.0, 0.0]))
    y = nz * np.exp(-t * decay) * level
    return fade(y.astype(np.float32), 0.0005, 0.008)


def openhat(rng, dur=0.42, decay=13.0):
    return hat(rng, dur=dur, decay=decay, level=0.42)


def shaker(rng, dur=0.075):
    n = int(dur * SR)
    t = tarr(n)
    nz = rng.standard_normal(n).astype(np.float32)
    nz = np.diff(nz, prepend=np.float32(0.0))
    env = np.minimum(t / 0.009, 1.0) * np.exp(-t * 55.0)
    return (nz * env * 0.3).astype(np.float32)


def rim(rng, dur=0.12):
    n = int(dur * SR)
    t = tarr(n)
    y = (np.sin(TP * 1750 * t) * np.exp(-t * 95) * 0.4 +
         np.sin(TP * 490 * t) * np.exp(-t * 38) * 0.55 +
         np.diff(rng.standard_normal(n).astype(np.float32), prepend=np.float32(0.0)) * np.exp(-t * 150) * 0.25)
    return fade(y.astype(np.float32), 0.0005, 0.01)


def tom(rng, dur=0.5, f0=190.0, f1=80.0):
    n = int(dur * SR)
    t = tarr(n)
    f = f1 + (f0 - f1) * np.exp(-t * 12.0)
    y = np.sin(TP * np.cumsum(f) / SR) * np.exp(-t * 6.5)
    return fade((y * 0.8).astype(np.float32), 0.001, 0.03)


def crash(rng, dur=1.7):
    n = int(dur * SR)
    t = tarr(n)
    nz = rng.standard_normal(n).astype(np.float32)
    nz = np.diff(nz, n=2, prepend=np.float32([0.0, 0.0]))
    y = nz * np.exp(-t * 2.6) * 0.36
    return fade(y.astype(np.float32), 0.002, 0.2)


def glitch(rng, dur=0.045):
    n = max(32, int(dur * SR))
    t = tarr(n)
    f = float(rng.uniform(700, 3200))
    y = (np.sin(TP * f * t) * np.exp(-t * 90) * 0.45 +
         np.diff(rng.standard_normal(n).astype(np.float32), prepend=np.float32(0.0)) * np.exp(-t * 120) * 0.4)
    return fade(y.astype(np.float32), 0.0005, 0.008)


DRUM_SYNTH = {
    'kick': kick, 'snare': snare, 'clap': clap, 'hat': hat, 'openhat': openhat,
    'shaker': shaker, 'rim': rim, 'tom': tom, 'crash': crash, 'glitch': glitch,
}
DRUM_GAIN = {'kick': 0.9, 'snare': 0.52, 'clap': 0.38, 'hat': 0.16, 'openhat': 0.16,
             'shaker': 0.1, 'rim': 0.24, 'tom': 0.5, 'crash': 0.32, 'glitch': 0.13}
DRUM_PAN = {'kick': 0.0, 'snare': 0.04, 'clap': -0.1, 'hat': 0.26, 'openhat': -0.22,
            'shaker': -0.36, 'rim': 0.3, 'tom': -0.25, 'crash': 0.15, 'glitch': 0.0}
DRUM_SEND = {'kick': 0.02, 'snare': 0.14, 'clap': 0.22, 'hat': 0.05, 'openhat': 0.1,
             'shaker': 0.05, 'rim': 0.2, 'tom': 0.22, 'crash': 0.32, 'glitch': 0.25}


def make_drum(name, rng):
    fn = DRUM_SYNTH.get(name, hat)
    return fn(rng)


# ------------------------------------------------------------------ melodic
def bass_note(freq, dur, bright=0.4):
    n = max(64, int(dur * SR))
    t = tarr(n)
    harm = 2 + int(bright * 8)
    y = saw(freq, n, harmonics=harm) * 0.5 + np.sin(TP * freq * t).astype(np.float32) * 0.8
    env = adsr(n, 0.006, 0.06, 0.78, 0.05)
    y = np.tanh(y * env * 1.35) * 0.65
    return fade(y.astype(np.float32), 0.002, 0.015)


def pad_voice(freq, n, harmonics=6, detune=7.0):
    t = tarr(n)
    l = saw(freq, n, -detune, harmonics) * 0.62 + np.sin(TP * freq * 0.5 * t) * 0.12 + np.sin(TP * freq * t + 0.6) * 0.32
    r = saw(freq, n, detune, harmonics) * 0.62 + np.sin(TP * freq * 0.5 * t) * 0.12 + np.sin(TP * freq * t + 1.8) * 0.32
    env = adsr(n, 0.65, 0.35, 0.8, 1.1)
    lfo = 1.0 + 0.045 * np.sin(TP * 0.16 * t + freq * 0.01)
    return np.stack([l * env * lfo, r * env * lfo], axis=1).astype(np.float32)


def keys_note(freq, dur, bright=0.5):
    n = max(64, int(dur * SR))
    t = tarr(n)
    idx = np.exp(-t * 5.5) * (1.1 + bright * 1.5) + 0.2
    y = np.sin(TP * freq * t + idx * np.sin(TP * freq * t))
    y += 0.16 * np.sin(TP * freq * 2 * t) * np.exp(-t * 4.0)
    tf = freq * 7.0
    if tf < 9000:
        y += 0.09 * np.sin(TP * tf * t) * np.exp(-t * 40.0)
    env = np.exp(-t * 1.4) * adsr(n, 0.004, 0.04, 0.9, 0.06)
    return fade((y * env * 0.5).astype(np.float32), 0.003, 0.02)


def pluck_note(freq, dur, bright=0.6, seed=0, decay=0.997, damp=1.0):
    N = max(2, int(round(SR / freq - 0.5)))
    total = max(int(dur * SR), N * 2)
    rng = np.random.default_rng(seed)
    buf = rng.uniform(-1, 1, N).astype(np.float32)
    for _ in range(int((1.0 - bright) * 5)):
        buf = 0.5 * (buf + np.roll(buf, 1))
    buf -= buf.mean()
    blocks = []
    prev2 = np.zeros(N, np.float32)
    prev = buf
    while len(blocks) * N < total:
        blocks.append(prev)
        nxt = (decay * 0.5 * (prev + prev2)).astype(np.float32)
        prev2, prev = prev, nxt
    y = np.concatenate(blocks)[:total]
    pk = float(np.max(np.abs(y[:min(total, N * 10)]))) + 1e-6
    y = y / pk * 0.8
    tt = tarr(total)
    y *= np.exp(-tt * 2.0 * damp)
    return fade(y.astype(np.float32), 0.001, 0.012)


def bell_note(freq, dur, ratio=3.4, index=2.2, decay=2.6):
    n = max(64, int(dur * SR))
    t = tarr(n)
    if freq * ratio > 7500:
        ratio = max(1.0, 7000.0 / freq)
    mod_env = np.exp(-t * (decay * 1.7))
    mod = np.sin(TP * freq * ratio * t + 0.3 * np.sin(TP * freq * 0.5 * t)) * index * mod_env
    y = np.sin(TP * freq * t + mod) * np.exp(-t * decay)
    y += 0.22 * np.sin(TP * freq * 2.01 * t) * np.exp(-t * decay * 1.9)
    return fade((y * 0.5).astype(np.float32), 0.002, 0.02)


def lead_note(freq, dur, timbre='saw', bright=0.5, vib=0.2, seed=0):
    n = max(64, int(dur * SR))
    t = tarr(n)
    v = vib * 0.011 * np.clip((t - 0.10) / 0.30, 0, 1)
    fmod = freq * (1.0 + v * np.sin(TP * 5.1 * t))
    phase = TP * np.cumsum(fmod) / SR
    if timbre == 'flute':
        rng = np.random.default_rng(seed)
        y = np.sin(phase) + 0.2 * bright * np.sin(2 * phase) + 0.05 * np.sin(3 * phase)
        breath = np.diff(rng.standard_normal(n).astype(np.float32), prepend=np.float32(0.0))
        y = y + breath * 0.05 * np.clip(t / 0.15, 0, 1) * np.exp(-t * 1.5)
    elif timbre == 'triangle':
        y = np.sin(phase) - np.sin(3 * phase) / 9.0 + np.sin(5 * phase) / 25.0
    elif timbre == 'square':
        y = square(freq, n, harmonics=9)
    else:
        y = np.zeros(n, np.float32)
        for k in range(1, 13):
            if freq * k > 9500:
                break
            y += (np.sin(k * phase) / k).astype(np.float32) * (1.0 if k == 1 else bright * 0.75)
        y *= 0.7
    env = adsr(n, 0.03, 0.1, 0.82, min(0.3, dur * 0.5))
    return fade((y * env).astype(np.float32), 0.004, 0.02)


def blip_note(freq, dur, kind='saw', decay=16.0):
    n = max(48, int(dur * SR))
    t = tarr(n)
    if kind == 'square':
        y = square(freq, n, harmonics=7) * 0.7
    elif kind == 'sine':
        y = np.sin(TP * freq * t)
    elif kind == 'bell':
        return bell_note(freq, dur, ratio=2.0, index=1.4, decay=6.0)
    else:
        y = saw(freq, n, harmonics=10) * 0.65
    env = np.exp(-t * decay) * np.minimum(t / 0.004, 1.0)
    return fade((y * env * 0.55).astype(np.float32), 0.001, 0.01)


ARP_TIMBRES = ('pluck', 'bell', 'saw', 'square', 'sine')


def arp_note(timbre, freq, dur, seed=0, bright=0.7):
    if timbre == 'pluck':
        return pluck_note(freq, dur, bright=bright, seed=seed, damp=1.4)
    if timbre == 'bell':
        return bell_note(freq, dur, ratio=2.0, index=1.5, decay=4.0)
    return blip_note(freq, dur, kind=timbre)


def crackle(n, rng, level=0.5):
    out = rng.standard_normal(n).astype(np.float32) * 0.012
    count = int(n / SR * 8)
    idx = rng.integers(0, max(1, n - 500), count)
    for i in idx:
        ln = int(rng.integers(25, 110))
        amp = float(rng.uniform(0.04, 0.28))
        env = np.exp(-np.arange(ln) / (ln * 0.3))
        out[i:i + ln] += (rng.standard_normal(ln).astype(np.float32) * env * amp).astype(np.float32)
    kernel = np.ones(3, np.float32) / 3.0
    out = np.convolve(out, kernel, mode='same').astype(np.float32)
    st = np.stack([out, np.roll(out, 11)], axis=1)
    return (st * (0.35 + level)).astype(np.float32)


def riser(dur, rng):
    n = int(dur * SR)
    t = tarr(n)
    nz = rng.standard_normal(n).astype(np.float32)
    nz = np.diff(nz, n=2, prepend=np.float32([0.0, 0.0]))
    sweep = np.sin(TP * np.cumsum(180.0 + 900.0 * (t / max(t[-1], 1e-6)) ** 2) / SR)
    env = (t / max(t[-1], 1e-6)) ** 2.2
    y = (nz * 0.22 + sweep * 0.12) * env
    return fade(y.astype(np.float32), 0.01, 0.05)
