# -*- coding: utf-8 -*-
"""Renders all Novera demo tracks to app/assets/audio and writes durations."""
import os, sys, json, time
from render import render_track, write_mp3
from tracks import TRACKS

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, '..', 'app', 'assets', 'audio'))
META = os.path.join(HERE, 'audio_meta.json')


def main():
    only = set(sys.argv[1:])
    os.makedirs(OUT, exist_ok=True)
    meta = {}
    if os.path.exists(META):
        try:
            with open(META, encoding='utf-8') as f:
                meta = json.load(f)
        except Exception:
            meta = {}
    for cfg in TRACKS:
        if only and cfg['name'] not in only:
            continue
        t0 = time.time()
        audio = render_track(cfg)
        path = os.path.join(OUT, cfg['name'] + '.mp3')
        size = write_mp3(path, audio)
        dur = len(audio) / 44100.0
        meta[cfg['name']] = {'duration': round(dur, 3), 'size': size}
        parts = os.path.join(HERE, 'meta_parts')
        os.makedirs(parts, exist_ok=True)
        with open(os.path.join(parts, cfg['name'] + '.json'), 'w', encoding='utf-8') as f:
            json.dump({'duration': round(dur, 3), 'size': size}, f)
        print('%-16s %6.2fs  %5.2f MB  (%4.1fs render)' % (cfg['name'], dur, size / 1e6, time.time() - t0), flush=True)
        del audio
    with open(META, 'w', encoding='utf-8') as f:
        json.dump(meta, f, indent=2)
    print('done ->', META, flush=True)


if __name__ == '__main__':
    main()
