#!/usr/bin/env python3
"""Idea 2 (STRATEGY round 2) on existing traces: how much of arm B's search a follow mode would skip.
Trace format (luck --trace --tracex): b0 x0 b1 x1 ... bT xT b_last 0 per game. Pairs r3/r4 share seeds and start boards."""
import numpy as np, sys
T = '/mnt/steamlibrary/g2048math/traces/'
SH = np.arange(0, 64, 4, dtype=np.uint64)
def games(f):
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); s = 0
    for e in z: yield w[s:e]; s = e + 1
def cells(b):  # exponents, shape (n,16)
    return ((b[:, None] >> SH) & np.uint64(15)).astype(np.int64)
def info(g):
    b = g[0:-1:2]; x = g[1:-1:2]; c = cells(b)
    emp = (c == 0).sum(1); ts = np.where(c > 0, 1 << c, 0).sum(1)
    return b, x, emp, ts
seeds = [int(s) for s in sys.argv[1:]] or [30010, 30011, 30012]
rows = []
for s in seeds:
    for ga, gb in zip(games(T + f'r3_s{s}.bin'), games(T + f'r4_s{s}.bin')):
        ba, xa, ea, ta = info(ga); bb, xb, eb, tb = info(gb)
        n = min(len(xa), len(xb)); d = np.flatnonzero(xa[:n] != xb[:n])
        k = int(d[0]) if len(d) else (n if len(xa) == len(xb) and np.array_equal(ga, gb) else n)
        same = len(d) == 0 and np.array_equal(ga, gb)
        rows.append((same, k, len(xb), eb, tb))
R = rows; N = len(R)
same = sum(r[0] for r in R); print(f"{N} pairs (rung 3 = A, rung 4 = B), {same} identical games ({100*same/N:.1f}%)")
k = np.array([r[1] for r in R]); L = np.array([r[2] for r in R])
dv = ~np.array([r[0] for r in R])
print(f"first differing move: median {np.median(k[dv]):.0f}, mean {k[dv].mean():.0f}, of games of mean length {L.mean():.0f} moves; share of B's moves before divergence {k.sum()/L.sum():.3f}")
# cost model per board: c(ply) = g**(ply-4); B = rung 4 (6 at 0-1 empty, 5 at 2, else 4); A = rung 3 (5 at 0-2, else 4)
def ply4(e): return np.where(e <= 1, 6, np.where(e == 2, 5, 4))
def ply3(e): return np.where(e <= 2, 5, 4)
E = np.concatenate([r[3] for r in R])
for g in (1.25, 2.0, 3.0, 4.0):
    c4 = (g ** (ply4(E) - 4)).sum(); c3 = (g ** (ply3(E) - 4)).sum()
    print(f"g {g}: rung 4 / rung 3 cost {c4/c3:.2f}")
def mult(g):
    full = fol = 0.0
    for same_, k_, L_, e, t in R:
        c = g ** (ply4(e) - 4); full += c.sum()
        gate = (e[:k_] <= 1)            # boards where B's rule differs from A's: B must search them itself
        fol += c[:k_][gate].sum() + c[k_:].sum()
    return full, fol
for g in (1.25, 2.0, 3.0, 4.0):
    f, o = mult(g); print(f"g {g}: B follow cost / B full cost {o/f:.3f}, multiplier on B {f/o:.2f}; with A reused for every arm, per read {(f+f/1.43*0+f)/(o):.2f} against playing A and B")
# tile-sum gates (g1h at 32512, deep arms at 28672 and 31744, A's 16384 techniques): share of B's cost at or above the gate
for g in (1.25, 3.0):
    for lo in (16384, 24576, 28672, 31744, 32512):
        tot = above = 0.0
        for same_, k_, L_, e, t in R:
            c = g ** (ply4(e) - 4); tot += c.sum(); above += c[t >= lo].sum()
        print(f"g {g}: gate at tile sum {lo}: share of B's cost from the gate {above/tot:.3f}, multiplier on B {tot/max(above,1e-9):.1f}")
