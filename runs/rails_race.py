#!/usr/bin/env python3
"""rails_race.py: measure several variants of the technique player against a base in rounds, and stop measuring a
variant once it is clearly worse than the base.

Usage: rails_race.py [--base "FLAGS"] [--chunk 1000] [--max 8000] [--seed 100] [--z 2.5] -- "FLAGS" "FLAGS" ...

Round k plays `chunk` games of the base and of every variant still in the race, all with seed + k. A variant leaves
the race when its 4096 rate or its 8192 rate is under the base by more than z standard errors of the difference and
the other rate is not above the base. The base always plays to --max. One line per variant at the end: games, the
2048, 4096, 8192 and 16384 rates, and the difference to the base on the 4096 and the 8192 in standard errors.
The winner of a race is the best of several, so its lead is flattered: confirm it on fresh seeds before keeping it.
Each rails run uses every hardware thread (16 are 1.28 times faster than 8 for this program), so the runs are not
started side by side."""
import subprocess, sys, re, math, time
a = sys.argv[1:]
def opt(k, d): return a[a.index(k) + 1] if k in a else d
base = opt('--base', '--v 13 --ahead 2 --w11 0 --margin 1000')
chunk, mx, seed, zc = int(opt('--chunk', 1000)), int(opt('--max', 8000)), int(opt('--seed', 100)), float(opt('--z', 2.5))
variants = a[a.index('--') + 1:] if '--' in a else []
TILES = [2048, 4096, 8192, 16384]
names = [''] + variants
n = [0] * len(names); c = [[0.0] * 4 for _ in names]; alive = [True] * len(names)
def run(flags, s):
    out = subprocess.run(['target/release/rails', str(chunk), str(s)] + base.split() + flags.split(), capture_output=True, text=True).stdout
    return [float(re.search(r'reach\s+%d:\s+([0-9.]+)%%' % t, out).group(1)) / 100 * chunk for t in TILES]
def z(i, k):
    p, q = c[i][k] / n[i], c[0][k] / n[0]
    se = math.sqrt(p * (1 - p) / n[i] + q * (1 - q) / n[0])
    return (p - q) / se if se > 0 else 0.0
t0 = time.time(); k = 0
while n[0] < mx:
    for i, f in enumerate(names):
        if not alive[i]: continue
        r = run(f, seed + k); n[i] += chunk
        for j in range(4): c[i][j] += r[j]
    for i in range(1, len(names)):
        if alive[i] and ((z(i, 1) < -zc and z(i, 2) <= 0) or (z(i, 2) < -zc and z(i, 1) <= 0)): alive[i] = False
    k += 1
    print(f"round {k}: {sum(alive)} of {len(names)} in the race, {time.time() - t0:.0f} s", file=sys.stderr, flush=True)
print(f"base: {base} | chunk {chunk}, seeds {seed} to {seed + k - 1} | {time.time() - t0:.0f} s")
for i, f in enumerate(names):
    rates = ' '.join(f"{100 * c[i][j] / n[i]:6.2f}" for j in range(4))
    tail = '' if i == 0 else f" | 4096 {z(i, 1):+5.1f} se, 8192 {z(i, 2):+5.1f} se{'' if alive[i] else ' | left the race'}"
    print(f"{n[i]:6d} games | {rates}{tail} | [{f if f else 'base'}]")
