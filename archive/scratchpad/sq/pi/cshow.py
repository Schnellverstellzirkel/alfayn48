# cshow (Lean 2026-11-27): print a few cascades (first board at 30720 to the 2048 merge, every 4th board) for ours and d8
import numpy as np, sys
def nibs(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def tsum(b): return sum(1 << v for v in nibs(b) if v)
def show(bs):
    rows = [[] for _ in range(4)]
    for b in bs:
        n = nibs(b)
        for r in range(4): rows[r].append(" ".join(f"{(1 << v) if v else '.':>5}" for v in n[4 * r:4 * r + 4]))
    for r in rows: print("   " + "  |  ".join(r))
def run(path, ng, skip, label):
    w = np.fromfile(path, '<u8'); z = np.flatnonzero(w == 0); s0 = 0; shown = 0
    for gi, e in enumerate(z):
        g = w[s0:e]; s0 = e + 1
        if gi < skip: continue
        B = g[0::2]
        ks = [k for k in range(len(B)) if tsum(int(B[k])) >= 30720]
        if not ks: continue
        k0 = ks[0]; k11 = next((k for k in range(k0, min(len(B), k0 + 80)) if 11 in nibs(int(B[k]))), None)
        if k11 is None: continue
        print(f"{label} game {gi}: first board at 30720 is move {k0}, the 2048 appears {k11 - k0} moves later")
        idx = list(range(k0 - 8, k11 + 1, 4))[:7]; show([int(B[k]) for k in idx]); shown += 1
        if shown >= ng: break
run('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n1211001.bin', 3, 0, 'd8')
run('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_30010.tr', 3, 0, 'ours')
