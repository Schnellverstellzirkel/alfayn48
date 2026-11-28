#!/usr/bin/env python3
"""rbread.py CONTROL.zst ARM.zst CONTROL.out ARM.out HI [SUMMAX]: the pairs with another outcome, split by what the two boards are at the band
starts from HI on: the same board, mirror images (same board up to symmetry), or neither. A pair that stands on mirror images is the same game."""
import sys, subprocess, numpy as np, collections
def load(f):
    raw = subprocess.run(["zstd", "-dc", f], stdout=subprocess.PIPE, check=True).stdout
    a = np.frombuffer(raw, dtype="<u8"); z = np.flatnonzero(a == 0); g = []; s = 0
    for e in z: g.append(a[s:e][0::2]); s = e + 1
    return g
M = np.uint64
def fh(b): return ((b & M(0x000F000F000F000F)) << M(12)) | ((b & M(0x00F000F000F000F0)) << M(4)) | ((b & M(0x0F000F000F000F00)) >> M(4)) | ((b & M(0xF000F000F000F000)) >> M(12))
def fv(b): return (b << M(48)) | ((b << M(16)) & M(0x0000FFFF00000000)) | ((b >> M(16)) & M(0x00000000FFFF0000)) | (b >> M(48))
def tr(b):
    o = np.zeros_like(b)
    for r in range(4):
        for c in range(4): o |= ((b >> M(4 * (4 * r + c))) & M(15)) << M(4 * (4 * c + r))
    return o
def canon(b):
    t = tr(b); v, tv = fv(b), fv(t); return np.max(np.stack([b, fh(b), v, fh(v), t, fh(t), tv, fh(tv)]), 0)
def tsum(b):
    t = np.zeros(len(b), dtype=np.int64)
    for i in range(16):
        e = ((b >> M(4 * i)) & M(15)).astype(np.int64); t += np.where(e > 0, 1 << e, 0)
    return t
C, A = load(sys.argv[1]), load(sys.argv[2]); X, Y = np.loadtxt(sys.argv[3], ndmin=2), np.loadtxt(sys.argv[4], ndmin=2); HI = int(sys.argv[5]); SM = int(sys.argv[6]) if len(sys.argv) > 6 else 31744
n = min(len(C), len(A)); kind = []; 
for g in range(n):
    cb, ab = C[g], A[g]; m = min(len(cb), len(ab)); cs = tsum(cb[:m]); st = "never both there"; 
    same = mir = False
    for k in range(HI // 1024, SM // 1024 + 1):
        i = int(np.searchsorted(cs, k * 1024))
        if i >= m: break
        st = "neither"
        if cb[i] == ab[i]: same = True; break
        if canon(cb[i:i + 1])[0] == canon(ab[i:i + 1])[0]: mir = True
    kind.append("same board" if same else "mirror images" if mir else st)
d = Y[:n, 0] - X[:n, 0]; kind = np.array(kind)
print(f"{n} pairs, band starts from {HI} to {SM}: " + ", ".join(f"{k}: {int((kind == k).sum())} pairs, {int(((kind == k) & (d != 0)).sum())} with another outcome ({int(((kind == k) & (d > 0)).sum())} up, {int(((kind == k) & (d < 0)).sum())} down)" for k in ("same board", "mirror images", "neither", "never both there")))
keep = kind != "mirror images"; se = lambda v: 100 * v.std(ddof=1) / np.sqrt(len(v))
d2 = np.where(keep, d, 0.0)
print(f"paired difference, all pairs: {100 * d.mean():+.2f} +- {se(d):.2f}; with the mirror pairs counted as the same game: {100 * d2.mean():+.2f} +- {se(d2):.2f}; variance ratio {d.var() / max(d2.var(), 1e-12):.2f}")
