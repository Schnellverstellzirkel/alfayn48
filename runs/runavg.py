#!/usr/bin/env python3
"""Running average of every save of a 3-stage trainer whose first two tables are frozen (tight.sh, band.sh, s3.sh).
The K-slot averages of tailavg2.sh stop at 8 saves. This one keeps a single file and adds every new save to it, so
the noise of the fixed rate falls as 1 / (number of saves) (MATH.md Lemma 19, Lemma 82) for the price of one file.
Only the last third of the file (the trained table) is read and updated, in place.
Usage: runavg.py NAME AFTER TAG POOL GAMES COUNT[,COUNT...]
  starts with save number AFTER of runs/collect_NAME.log (0 = the first), and scores the average at 1-ply from POOL
  each time the number of saves in it reaches one of the COUNTs. Tags TAG_runN in eval/gpu_eval.txt. The evaluator
  options G2048_TIGHT / G2048_SUMSPLIT come from the environment. Output: nets/NAME_runavg.bin."""
import sys, os, time, shutil, subprocess, numpy as np
name, after, tag, pool, games = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
counts = set(int(c) for c in sys.argv[6].split(','))
N = '/mnt/steamlibrary/g2048math/nets'; out = f'{N}/{name}_runavg.bin'; log = f'runs/collect_{name}.log'
k = after; n = 0
while n < max(counts):
    lines = open(log).read().splitlines() if os.path.exists(log) else []
    if len(lines) <= k: time.sleep(30); continue
    slot = f"{N}/{lines[k].split('-> ')[1].strip()}"; k += 1
    size = os.path.getsize(slot); third = size // 3
    if n == 0:
        shutil.copyfile(slot, out); n = 1
    else:
        x = np.fromfile(slot, dtype=np.float32, offset=2 * third)
        m = np.memmap(out, dtype=np.float32, mode='r+', offset=2 * third)
        n += 1; x -= m; x /= np.float32(n); m += x; m.flush(); del m, x   # in place: 1 GB at the peak
    print(f"{time.strftime('%H:%M:%S')} {lines[k - 1].split()[1:3]} added, {n} saves in the average", flush=True)
    if n in counts:
        r = subprocess.run(['runs/geq3.sh', f'{tag}_run{n}', out, '1', games, '--pool', pool, '--stopwin'], capture_output=True, text=True)
        print(r.stdout.strip()[:40], r.stdout.strip()[150:330], flush=True)
