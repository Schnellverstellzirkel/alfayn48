# away.py (Lean 2026-11-27, coordinator's (c)): home and away rates of st11k's terminal on every trace of the live conf on disk (key
# a81d905e0877: empty_4000_1..5, empty_500_*, empty_10, own16384_*, own23552_*, own26880_*; the .out first field is the 32768 win).
# Per game, st11k's first terminal: the first played afterstate from an st11k board (tile sum 28928+, 16384 8192 4096, no 2048) that
# holds the 2048 (target) or a cascade (doubled_t with --dup 7: a pair of 2^w, w 7..10, with one tile each of 2^(w+1)..1024). Home as
# live st11k reads it: the target fits bcde, a cascade fits acde (in any turn). Also where the 2048 then lands (the first afterstate
# with 16384 8192 4096 2048 fits bcde or not). Out: rates with standard errors, the away/home ratio with its delta-method error.
import sys, glob, numpy as np
from multiprocessing import Pool
def cells(v): return [(v >> (4 * i)) & 15 for i in range(16)]
def pat8(p):
    def rot(c): return [c[4 * (3 - (i % 4)) + i // 4] for i in range(16)]
    def flip(c): return [c[4 * (i // 4) + 3 - (i % 4)] for i in range(16)]
    c = cells(p); o = []
    for k in range(8):
        q = c
        for _ in range(k % 4): q = rot(q)
        if k >= 4: q = flip(q)
        o.append((sum(15 << (4 * i) for i in range(16) if q[i]), sum(v << (4 * i) for i, v in enumerate(q))))
    return o
HW, HD = pat8(0xbcde), pat8(0xacde)
def fits(b, P): return any(b & m == q for m, q in P)
def doubled(b):
    cnt = [0] * 16
    for v in cells(b): cnt[v] += 1
    return any(cnt[w] == 2 and all(cnt[u] == 1 for u in range(w + 1, 11)) for w in range(7, 11))
def tiles(x):
    s = np.zeros(len(x), np.int32); f = np.zeros(len(x), np.uint8)
    for i in range(16):
        e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int32); s += np.where(e > 0, np.left_shift(1, e), 0)
        f |= np.where((e >= 11) & (e <= 14), np.left_shift(1, np.clip(e - 11, 0, 3)), 0).astype(np.uint8)
    return s, f
def one(tr):
    d = np.memmap(tr, dtype='<u8', mode='r'); z = np.flatnonzero(np.asarray(d) == 0); st = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(tr[:-3] + '.out')]; out = []
    for gi in range(len(z)):
        g = np.asarray(d[st[gi]:z[gi]]); n2 = len(g) // 2; b, x = g[0:2 * n2:2], g[1:2 * n2:2]; s, f = tiles(b); sx, fx = tiles(x)
        cand = np.flatnonzero((s >= 28928) & (f & 14 == 14) & (f & 1 == 0))
        kind, home, land = None, None, None
        for i in cand:
            xi = int(x[i])
            if fx[i] & 1: kind, home = 't', fits(xi, HW); break
            if doubled(xi): kind, home = 'd', fits(xi, HD); break
        if kind is None: out.append((0, 0, 0, won[gi], bool((fx & 15 == 15).any()), 0)); continue
        j = np.flatnonzero(fx & 15 == 15); land = fits(int(x[j[0]]), HW) if len(j) else None
        out.append((1 if kind == 't' else 2, int(home), -1 if land is None else int(land), won[gi], len(j) > 0, int(s[i])))
    return tr.split('/')[-1], out
if __name__ == "__main__":
    fs = sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_*.tr'))
    with Pool(int(sys.argv[1]) if len(sys.argv) > 1 else 4) as p: res = p.map(one, fs, chunksize=1)
    rows = []
    for name, o in res: rows += o; print(f"{name}: {len(o)} games")
    R = np.array(rows); kind, home, land, won, made, tsum = R.T; n = len(R); T = kind > 0
    print(f"all: {n} games, {T.sum()} with an st11k terminal (target {int((kind == 1).sum())}, cascade {int((kind == 2).sum())})")
    def rate(m): p = won[m].mean(); return p, np.sqrt(p * (1 - p) / m.sum()), int(m.sum())
    H, A = T & (home == 1), T & (home == 0); ph, sh, nh = rate(H); pa, sa, na = rate(A); r = pa / ph; sr = r * np.sqrt((sa / pa) ** 2 + (sh / ph) ** 2)
    print(f"home terminals: {nh}, 32768 {ph:.4f} +- {sh:.4f}; away terminals: {na}, 32768 {pa:.4f} +- {sa:.4f}; away/home {r:.3f} +- {sr:.3f}")
    for k, nm in ((1, "target"), (2, "cascade")):
        for hv, hn in ((1, "home"), (0, "away")):
            m = T & (kind == k) & (home == hv)
            if m.sum(): p, s_, c = rate(m); print(f"  {nm} {hn}: n {c}, 32768 {p:.4f} +- {s_:.4f}")
    for lv, ln in ((1, "2048 lands home (bcde)"), (0, "2048 lands away"), (-1, "no 2048 made")):
        m = A & (land == lv)
        if m.sum(): p, s_, c = rate(m); print(f"  away terminal, {ln}: n {c}, 32768 {p:.4f} +- {s_:.4f}")
    for lv, ln in ((1, "2048 lands home"), (0, "2048 lands away"), (-1, "no 2048 made")):
        m = H & (land == lv)
        if m.sum(): p, s_, c = rate(m); print(f"  home terminal, {ln}: n {c}, 32768 {p:.4f} +- {s_:.4f}")
    for lo, hi in ((28928, 30591), (30592, 30719), (30720, 31232)):
        mh, ma = H & (tsum >= lo) & (tsum <= hi), A & (tsum >= lo) & (tsum <= hi)
        print(f"  terminals at tile sums {lo}-{hi}: home {int(mh.sum())} (32768 {won[mh].mean() if mh.any() else float('nan'):.4f}), away {int(ma.sum())} (32768 {won[ma].mean() if ma.any() else float('nan'):.4f})")
