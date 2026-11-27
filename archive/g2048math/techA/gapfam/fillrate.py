# fillrate.py TRACE...: of games that reach a board with a 16384, no 8192 and tile sum 22528+ (h 13 band) / a 16384 and an 8192, no 4096,
# tile sum 26624+ (h 12 band), the share that later make the missing tile (the gap fill): the real stage pass rate of our player there.
import numpy as np, sys
res = {13: [0, 0], 12: [0, 0]}
for f in sys.argv[1:]:
    d = np.fromfile(f, dtype='<u8'); z = np.where(d == 0)[0]; st = 0
    for e in z:
        g = d[st:e:2]; st = e + 1
        if len(g) == 0: continue
        has = {k: np.zeros(len(g), bool) for k in (12, 13, 14)}; s = np.zeros(len(g), np.int64)
        for c in range(16):
            v = ((g >> np.uint64(4 * c)) & np.uint64(15)).astype(np.int64); s += np.where(v > 0, 1 << v, 0)
            for k in has: has[k] |= v == k
        for h, lo, need in ((13, 22528, []), (12, 26624, [13])):
            ok = has[14] & ~has[h] & (s >= lo)
            for q in need: ok &= has[q]
            i = np.argmax(ok) if ok.any() else -1
            if i < 0: continue
            res[h][0] += 1; res[h][1] += int(has[h][i:].any())
for h in res: print(f"h {h}: {res[h][0]} games reach the band, {res[h][1]} fill the gap ({100 * res[h][1] / max(res[h][0], 1):.2f}%)")
