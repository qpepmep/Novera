# -*- coding: utf-8 -*-
"""Runs gen_audio in parallel worker processes (one per track) and merges metadata."""
import os, sys, json, time, subprocess
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
GEN = os.path.join(HERE, 'gen_audio.py')
META = os.path.join(HERE, 'audio_meta.json')
OUT = os.path.normpath(os.path.join(HERE, '..', 'docs', 'assets', 'audio'))
from tracks import TRACKS

names = [c['name'] for c in TRACKS]
if len(sys.argv) > 1:
    names = sys.argv[1:]


def run(name):
    t0 = time.time()
    p = subprocess.run([sys.executable, '-u', GEN, name], cwd=HERE, capture_output=True, text=True, encoding='utf-8', errors='replace')
    return name, p.returncode, p.stdout.strip(), p.stderr.strip(), time.time() - t0


if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    workers = max(1, min(len(names), (os.cpu_count() or 4)))
    print('cores:', os.cpu_count(), 'workers:', workers, 'tracks:', names, flush=True)
    with ThreadPoolExecutor(max_workers=workers) as ex:
        for name, rc, out, err, dt in ex.map(run, names):
            print('[%s] rc=%s %.1fs' % (name, rc, dt), flush=True)
            if out:
                print(out, flush=True)
            if err:
                print(err[-1500:], flush=True)
    parts = os.path.join(HERE, 'meta_parts')
    meta = {}
    if os.path.isdir(parts):
        for fn in os.listdir(parts):
            if fn.endswith('.json'):
                try:
                    with open(os.path.join(parts, fn), encoding='utf-8') as f:
                        meta[fn[:-5]] = json.load(f)
                except Exception:
                    pass
    with open(META, 'w', encoding='utf-8') as f:
        json.dump(meta, f, indent=2)
    print('files:', sorted(os.listdir(OUT)), flush=True)
    print('meta:', meta, flush=True)
