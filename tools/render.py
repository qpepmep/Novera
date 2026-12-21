# -*- coding: utf-8 -*-
"""Arrangement renderer: turns track configs into mastered stereo MP3."""
import math
import numpy as np
import lameenc
from synth import (SR, TP, hz, tarr, saw, square, adsr, fade, make_drum, DRUM_GAIN,
                   DRUM_PAN, DRUM_SEND, bass_note, pad_voice, keys_note, pluck_note,
                   bell_note, lead_note, arp_note, crackle, riser)

CHORDS = {
    'min': [0, 3, 7], 'maj': [0, 4, 7], 'min7': [0, 3, 7, 10], 'min9': [0, 3, 7, 10, 14],
    'maj7': [0, 4, 7, 11], 'maj9': [0, 4, 7, 11, 14], 'sus2': [0, 2, 7], 'sus4': [0, 5, 7],
    'add9': [0, 4, 7, 14], 'min6': [0, 3, 7, 9], 'dom7': [0, 4, 7, 10],
    'min11': [0, 3, 7, 10, 14], 'maj6': [0, 4, 7, 9],
}


class Mix:
    def __init__(self, n):
        self.n = n
        self.drums = np.zeros((n, 2), np.float32)
        self.bass = np.zeros((n, 2), np.float32)
        self.pad = np.zeros((n, 2), np.float32)
        self.mel = np.zeros((n, 2), np.float32)
        self.send = np.zeros((n, 2), np.float32)

    def add(self, bus, start, sig, gain=1.0, pan=0.0, send=0.0):
        if sig is None or len(sig) == 0:
            return
        start = int(max(0, start))
        if start >= self.n:
            return
        end = min(self.n, start + len(sig))
        m = end - start
        if m <= 0:
            return
        if sig.ndim == 1:
            ang = (pan + 1.0) * math.pi / 4.0
            gl = math.cos(ang) * 1.15 * gain
            gr = math.sin(ang) * 1.15 * gain
            if bus is not None:
                bus[start:end, 0] += sig[:m] * gl
                bus[start:end, 1] += sig[:m] * gr
            if send > 0:
                self.send[start:end, 0] += sig[:m] * gl * send
                self.send[start:end, 1] += sig[:m] * gr * send
        else:
            if bus is not None:
                bus[start:end] += sig[:m] * gain
            if send > 0:
                self.send[start:end] += sig[:m] * gain * send


def make_ir(rng, decay=3.0, length=2.4, predelay=0.022):
    m = int(length * SR)
    t = tarr(m)
    ir = rng.standard_normal((m, 2)).astype(np.float32) * np.exp(-t * decay)[:, None]
    for _ in range(2):
        ir = 0.5 * (ir + np.roll(ir, 1, axis=0))
    a = int(0.005 * SR)
    ir[:a] *= np.linspace(0, 1, a, dtype=np.float32)[:, None]
    pd = int(predelay * SR)
    ir = np.concatenate([np.zeros((pd, 2), np.float32), ir], axis=0)
    ir /= np.sqrt(np.sum(ir ** 2, axis=0, keepdims=True)) + 1e-9
    return ir


def fft_conv(x, h):
    n = len(x) + len(h) - 1
    N = 1 << (n - 1).bit_length()
    X = np.fft.rfft(x, N)
    H = np.fft.rfft(h, N)
    y = np.fft.irfft(X * H, N)[:len(x)]
    return y.astype(np.float32)


def section_map(sections):
    out = []
    for name, count in sections:
        out += [name] * count
    return out


def render_track(cfg):
    rng = np.random.default_rng(cfg.get('seed', 1))
    bpm = cfg['bpm']
    spb = 60.0 / bpm
    beat_len = spb * SR
    step16 = beat_len / 4.0
    bars = cfg['bars']
    bar_len = int(beat_len * 4)
    n = bar_len * bars + int(cfg.get('tail', 2.2) * SR)
    mix = Mix(n)
    secs = section_map(cfg['sections'])
    assert len(secs) == bars, 'sections must add up to bars'
    prog = cfg['prog']
    root = cfg['root']
    levels = cfg['levels']
    swing = cfg.get('swing', 0.0) * step16
    kick_times = []

    for bar in range(bars):
        sec = secs[bar]
        lv = levels.get(sec, {})
        bar_start = bar * bar_len
        off, quality = prog[bar % len(prog)]
        chord = CHORDS.get(quality, CHORDS['min'])

        # ------------------------------------------------ pads
        pg = lv.get('pad', 0)
        if pg > 0:
            plen = bar_len + int(1.15 * SR)
            for j, interval in enumerate(chord):
                midi = root + off + interval
                if midi > 86:
                    midi -= 12
                freq = hz(midi)
                sig = pad_voice(freq, plen, cfg.get('pad_harmonics', 6), cfg.get('pad_detune', 7.0))
                g = pg * cfg.get('pad_gain', 0.11) * (0.55 if interval >= 12 else 1.0)
                mix.add(mix.pad, bar_start, sig, gain=g, pan=(j - (len(chord) - 1) / 2) * 0.12, send=0.5)
            low = hz(root + off - 12)
            if low > 30:
                mix.add(mix.pad, bar_start, pad_voice(low, plen, 4, 4.0), gain=pg * 0.045, pan=0, send=0.35)

        # ------------------------------------------------ keys / chords
        kc = cfg.get('keys')
        kg = lv.get('keys', 0) if kc else 0
        if kc and kg > 0:
            pat = kc['pattern']
            timbre = kc.get('timbre', 'ep')
            klen = kc.get('len_beats', 1.6) * spb * kc.get('gate', 0.92)
            for step, ch in enumerate(pat):
                if ch == '.':
                    continue
                vel = 1.0 if ch == 'x' else 0.62
                st = bar_start + step * step16 + (swing if step % 2 else 0)
                for j, interval in enumerate(chord):
                    midi = root + off + interval + 12 * kc.get('octave', 0)
                    freq = hz(midi)
                    if freq > 4200:
                        continue
                    if timbre == 'pluck':
                        sig = pluck_note(freq, klen, kc.get('bright', 0.5), int(rng.integers(1 << 30)))
                    elif timbre == 'bell':
                        sig = bell_note(freq, klen, ratio=2.0, index=1.3, decay=3.2)
                    else:
                        sig = keys_note(freq, klen, kc.get('bright', 0.5))
                    strum = kc.get('strum', 0.0) * j * SR
                    pan = (j - (len(chord) - 1) / 2) * kc.get('spread', 0.16)
                    mix.add(mix.mel, int(st + strum), sig, gain=kg * kc.get('gain', 0.13) * vel,
                            pan=pan, send=kc.get('send', 0.2))

        # ------------------------------------------------ arpeggio
        ac = cfg.get('arp')
        ag = lv.get('arp', 0) if ac else 0
        if ac and ag > 0:
            div = int(ac.get('div', 1))
            mask = ac['mask']
            patt = ac['pattern']
            tones = chord + [12 + i for i in chord] + [24]
            sustain = ac.get('sustain', 2.0) * step16 * div / SR
            hit = 0
            for step in range(0, 16, div):
                ch = mask[step % len(mask)]
                if ch == '.':
                    continue
                vel = 1.0 if ch == 'x' else 0.55
                idx = patt[hit % len(patt)]
                hit += 1
                midi = root + 12 * ac.get('octave', 1) + off + tones[idx % len(tones)]
                freq = hz(midi)
                if freq > 5000:
                    freq /= 2
                sig = arp_note(ac.get('timbre', 'pluck'), freq, sustain,
                               int(rng.integers(1 << 30)), ac.get('bright', 0.7))
                st = int(bar_start + step * step16 + (swing if step % 2 else 0))
                pan = ac.get('pan', 0.0) + 0.3 * math.sin(hit * 1.7)
                mix.add(mix.mel, st, sig, gain=ag * ac.get('gain', 0.1) * vel,
                        pan=pan, send=ac.get('send', 0.35))

        # ------------------------------------------------ lead
        lc = cfg.get('lead')
        lg = lv.get('lead', 0) if lc else 0
        if lc and lg > 0:
            loop = lc.get('loop', 32)
            bar_beat0 = bar * 4.0
            for (mb, moff, mdur) in lc['melody']:
                k = math.ceil((bar_beat0 - mb) / loop)
                beat = mb + k * loop
                if bar_beat0 <= beat < bar_beat0 + 4.0:
                    st = int(bar_start + (beat - bar_beat0) * beat_len)
                    midi = root + 12 * lc.get('octave', 1) + moff
                    dur = mdur * spb * lc.get('gate', 0.9)
                    sig = lead_note(hz(midi), dur, lc.get('timbre', 'saw'), lc.get('bright', 0.5),
                                    lc.get('vib', 0.2), int(rng.integers(1 << 30)))
                    mix.add(mix.mel, st, sig, gain=lg * lc.get('gain', 0.2),
                            pan=lc.get('pan', 0.05), send=lc.get('send', 0.3))

        # ------------------------------------------------ bell motif
        bc = cfg.get('bell')
        bg = lv.get('bell', 0) if bc else 0
        if bc and bg > 0:
            loop = bc.get('loop', 16)
            bar_beat0 = bar * 4.0
            for (mb, moff, mdur) in bc['melody']:
                k = math.ceil((bar_beat0 - mb) / loop)
                beat = mb + k * loop
                if bar_beat0 <= beat < bar_beat0 + 4.0:
                    st = int(bar_start + (beat - bar_beat0) * beat_len)
                    midi = root + 12 * bc.get('octave', 2) + moff
                    dur = mdur * spb * bc.get('gate', 0.95)
                    sig = bell_note(hz(midi), dur, bc.get('ratio', 3.2), bc.get('index', 2.0), bc.get('decay', 2.2))
                    mix.add(mix.mel, st, sig, gain=bg * bc.get('gain', 0.08),
                            pan=bc.get('pan', -0.1), send=bc.get('send', 0.55))

        # ------------------------------------------------ drums
        for name, pat in cfg.get('drums', {}).items():
            dg = lv.get(name, 0)
            if dg <= 0:
                continue
            for step, ch in enumerate(pat):
                if ch == '.':
                    continue
                vel = 1.0 if ch == 'x' else (0.62 if ch == 'o' else 0.42)
                st = int(bar_start + step * step16 + (swing if (step % 2 and name != 'kick') else 0))
                if name == 'kick':
                    kick_times.append(st)
                sig = make_drum(name, rng)
                pan = float(rng.uniform(-0.7, 0.7)) if name in ('glitch', 'perc') else DRUM_PAN.get(name, 0)
                mix.add(mix.drums, st, sig, gain=dg * DRUM_GAIN.get(name, 0.3) * vel,
                        pan=pan, send=DRUM_SEND.get(name, 0.05))

        # fill + crash at section edges
        if cfg.get('fills', True):
            nxt = secs[bar + 1] if bar + 1 < bars else None
            if nxt is not None and nxt != sec and sec in ('B', 'final', 'drop'):
                for k in range(4):
                    st = int(bar_start + (12 + k) * step16)
                    mix.add(mix.drums, st, make_drum('snare', rng),
                            gain=(lv.get('snare', 0.5) or 0.5) * 0.42 * (0.5 + 0.17 * k),
                            pan=0.02, send=0.16)
            if bar > 0 and sec in ('final', 'drop') and secs[bar - 1] != sec:
                mix.add(mix.drums, bar_start, make_drum('crash', rng), gain=0.32, pan=0.1, send=0.4)

        # ------------------------------------------------ bass
        bcfg = cfg.get('bass')
        bgain = lv.get('bass', 0) if bcfg else 0
        if bcfg and bgain > 0:
            pat = bcfg['pattern']
            notes = bcfg.get('notes', [0])
            positions = [i for i, c in enumerate(pat) if c != '.']
            for ti, step in enumerate(positions):
                ch = pat[step]
                vel = 1.0 if ch == 'x' else 0.68
                nxt = positions[ti + 1] if ti + 1 < len(positions) else 16
                gap = nxt - step
                if gap <= 0:
                    gap += 16
                dur = max(0.09, step16 * gap * bcfg.get('gate', 0.86) / SR)
                midi = root - 12 + off + notes[ti % len(notes)]
                st = int(bar_start + step * step16)
                sig = bass_note(hz(midi), dur, bcfg.get('bright', 0.4))
                mix.add(mix.bass, st, sig, gain=bgain * bcfg.get('gain', 0.4) * vel, pan=0.0, send=0.03)

    # ---------------------------------------------------- sidechain
    sc = cfg.get('sidechain', 0.0)
    if kick_times and sc > 0:
        env = np.ones(n, np.float32)
        L = int(0.32 * SR)
        tt = np.arange(L, dtype=np.float32) / SR
        shape = (1.0 - sc * np.exp(-tt / 0.11)).astype(np.float32)
        for st in kick_times:
            if st >= n:
                continue
            e = min(n, st + L)
            m = e - st
            env[st:e] *= shape[:m]
        mix.pad *= env[:, None]
        mix.bass *= (1.0 - (1.0 - env) * 0.55)[:, None]

    # ---------------------------------------------------- fx
    if cfg.get('crackle', 0) > 0:
        mix.add(mix.drums, 0, crackle(n, rng, cfg['crackle']), gain=1.0, pan=0.0)

    if cfg.get('risers', True):
        for bar in range(1, bars):
            if secs[bar] == 'final' and secs[bar - 1] != 'final':
                mix.add(mix.mel, (bar - 1) * bar_len, riser(bar_len / SR, rng), gain=0.13, pan=0.0, send=0.35)

    # ---------------------------------------------------- reverb
    ir = make_ir(rng, cfg.get('reverb_decay', 3.0), cfg.get('reverb_len', 2.4))
    wet = np.zeros_like(mix.send)
    for ch in range(2):
        wet[:, ch] = fft_conv(mix.send[:, ch], ir[:, ch])

    master = mix.drums + mix.bass + mix.pad + mix.mel + wet * cfg.get('reverb_gain', 0.9)

    # ping-pong delay on melodic bus
    dly_amt = cfg.get('delay', 0.0)
    if dly_amt > 0:
        d = int(spb * 0.75 * SR)
        dly = np.zeros_like(mix.mel)
        for k in range(1, 4):
            shift = d * k
            if shift >= n:
                break
            g = dly_amt ** k
            dly[shift:, 0] += mix.mel[:-shift, 1] * g
            dly[shift:, 1] += mix.mel[:-shift, 0] * g
        master += dly * 0.45

    peak = float(np.max(np.abs(master))) + 1e-9
    master = master / peak * 1.25
    master = (np.tanh(master) / math.tanh(1.25) * 0.94).astype(np.float32)
    fi = int(0.02 * SR)
    master[:fi] *= np.linspace(0, 1, fi, dtype=np.float32)[:, None]
    fo = min(int(2.0 * SR), int(n * 0.25))
    master[-fo:] *= np.linspace(1, 0, fo, dtype=np.float32)[:, None]
    return np.clip(master, -1.0, 1.0)


def write_mp3(path, stereo, bitrate=128):
    pcm = (np.clip(stereo, -1.0, 1.0) * 32767.0).astype('<i2')
    enc = lameenc.Encoder()
    enc.set_bit_rate(bitrate)
    enc.set_in_sample_rate(SR)
    enc.set_channels(2)
    enc.set_quality(2)
    data = enc.encode(pcm.tobytes()) + enc.flush()
    with open(path, 'wb') as f:
        f.write(data)
    return len(data)
