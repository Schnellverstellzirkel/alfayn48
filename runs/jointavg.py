#!/usr/bin/env python3
"""Moving average of the saves of a joint trainer (runs/joint.sh), without slot copies (a save is several GB).
After each save of weights/NAME.bin the tables FIRST.. of the save are folded into nets/NAME_ema.bin:
average += (save - average) / min(number of saves, WINDOW). The noise of the fixed rate falls to about
1 / (2 WINDOW - 1) of a single save (MATH.md Lemma 19, Lemma 82). Tables below FIRST are frozen and stay as copied.
Every EVERY saves the average is scored at 1-ply on the CPU (bandsearch, seed 7) from POOL, if 7 GB of memory are free.
The table rule (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP) comes from the environment.
Usage: jointavg.py NAME TRAINER_PID STAGES FIRST WINDOW EVERY POOL GAMES"""
import sys, os, time, shutil, subprocess, numpy as np
name, pid, stages, first, window, every, pool, games = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6]), sys.argv[7], sys.argv[8]
src = f'weights/{name}.bin'; out = f'/mnt/steamlibrary/g2048math/nets/{name}_ema.bin'
def alive():
    try: os.kill(pid, 0); return True
    except OSError: return False
def avail_gb():
    for l in open('/proc/meminfo'):
        if l.startswith('MemAvailable'): return int(l.split()[1]) / 1048576
# the number of saves folded in so far is kept beside the average, so a restart of the trainer goes on with the same
# average (before 2026-11-11 a restart copied the next save over it)
cnt = out + '.n'
last = os.path.getmtime(src); n = int(open(cnt).read()) if os.path.exists(cnt) and os.path.exists(out) else 0
while True:
    time.sleep(20)
    m = os.path.getmtime(src)
    if m == last:
        if not alive(): break
        continue
    time.sleep(8); last = os.path.getmtime(src)
    f = open(src, 'rb'); size = os.fstat(f.fileno()).st_size; tl = size // stages   # the open file stays the same save if the trainer renames a new one over it
    n += 1
    if n == 1:
        with open(out + '.tmp', 'wb') as g: shutil.copyfileobj(f, g, 1 << 24)
        os.replace(out + '.tmp', out)
    else:
        w = np.float32(1.0 / min(n, window))
        for t in range(first, stages):
            f.seek(t * tl); x = np.fromfile(f, dtype=np.float32, count=tl // 4)
            a = np.memmap(out, dtype=np.float32, mode='r+', offset=t * tl, shape=(tl // 4,))
            x -= a; x *= w; a += x; a.flush(); del a, x
    f.close()
    open(cnt + '.tmp', 'w').write(str(n)); os.replace(cnt + '.tmp', cnt)
    print(f"{time.strftime('%H:%M:%S')} save {n} folded in", flush=True)
    if n % every == 0 or n == 1:
        if avail_gb() < 7: print(f"{time.strftime('%H:%M:%S')} no score: {avail_gb():.1f} GB of memory available", flush=True); continue
        r = subprocess.run(['nice', '-n', '5', 'target/release/bandsearch', out, pool, games, '7', '1'], capture_output=True, text=True)
        line = r.stdout.strip().splitlines()[-1] if r.stdout.strip() else r.stderr.strip()[-300:]
        open('eval/joint.txt', 'a').write(f"{name} ema{window} save {n} | {line}\n")
        print(f"{time.strftime('%H:%M:%S')} save {n}: {line[-150:]}", flush=True)
