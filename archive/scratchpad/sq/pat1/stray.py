# exact union value of two afterstates per line (lift, keep): mean over spawn boards of keep9999v_L0 (canonical lookup), a 32768 counts 1.
# Usage: stray.py KEEP.bin LINES.txt  (lines: board lift keep live_diff 'sum' S)
import sys, numpy as np
k = np.fromfile(sys.argv[1], dtype=[('k', '<u8'), ('v', '<f4'), ('m', '<f4')])
P = []
for t in range(4):
    m = np.rot90(np.arange(16).reshape(4, 4), t); P += [m.flatten(), m.T.flatten()]
def canon(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]
    return min(sum(c[pm[i]] << (4 * i) for i in range(16)) for pm in P)
def val(b):
    if any(((b >> (4 * i)) & 15) == 15 for i in range(16)): return 1.0
    c = canon(b); p = np.searchsorted(k['k'], c)
    if p < len(k) and k['k'][p] == c and not np.isnan(k['v'][p]): return float(k['v'][p])
    return None
def aval(a):
    s = w = 0.0; miss = 0.0; n = 0
    for i in range(16):
        if (a >> (4 * i)) & 15: continue
        n += 1
        for t, p in ((1, 0.9), (2, 0.1)):
            v = val(a | (t << (4 * i)))
            if v is None: miss += p
            else: s += p * v; w += p
    return (s / w if w else None), (miss / n if n else 1.0)
rows = []
for l in open(sys.argv[2]):
    f = l.split(); b, la, ka = (int(x, 16) for x in f[:3]); live = float(f[3]); S = int(f[5])
    (vl, ml), (vk, mk) = aval(la), aval(ka)
    full = ml == 0 and mk == 0
    print(f'{f[0]} sum {S}: lift {vl if vl is None else round(vl, 4)} (missing {ml:.2f}), keep {vk if vk is None else round(vk, 4)} (missing {mk:.2f}), exact lift minus keep {"-" if vl is None or vk is None else f"{vl - vk:+.4f}"}, live {live:+.4f}')
    if full: rows.append((vl - vk, live))
if rows:
    d = np.array(rows); print(f'complete pairs {len(d)} of the lines: exact lift minus keep mean {d[:, 0].mean():+.4f} (lift better on {(d[:, 0] > 1e-6).sum()}, worse on {(d[:, 0] < -1e-6).sum()}), live mean {d[:, 1].mean():+.4f}, correlation {np.corrcoef(d[:, 0], d[:, 1])[0, 1] if len(d) > 2 else float("nan"):.3f}')
else: print('no line has every spawn board of both afterstates in the keep set')
