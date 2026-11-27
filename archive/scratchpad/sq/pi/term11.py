# term11.py (Lean 2026-11-27, from term12.py): the st11k terminal (first afterstate with 16384, 8192, 4096 and 2048) and the 32768.
# term12.py (Lean 2026-11-27): st12i's way out is the 4096 terminal (the live table takes 0 of 9.3e6 list-exit occurrences on the base
# traces). Does the shape of the board where the 4096 is made predict the downstream outcome? Per base-trace game (12,000, the 11-24
# player): the first afterstate holding 16384, 8192 and 4096 (the st12i terminal), its features (feat.py), and whether the game then makes
# the 2048 with 16384, 8192 and 4096 on the board, and the 32768.
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
T = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_'; B, F11, W = [], [], []
def bits(x):
    f = np.zeros(len(x), np.uint8)
    for i in range(16):
        e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int32); f |= np.where((e >= 11) & (e <= 14), np.left_shift(1, np.clip(e - 11, 0, 3)), 0).astype(np.uint8)
    return f
for k in (1, 2, 3):
    d = np.memmap(f'{T}{k}.tr', dtype='<u8', mode='r'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; won = [l.startswith('1') for l in open(f'{T}{k}.out')]
    for gi in range(len(z)):
        x = np.asarray(d[st[gi]:z[gi]]); f = bits(x); i = np.flatnonzero(f & 15 == 15)
        if not len(i): continue
        B.append(int(x[i[0]])); F11.append(True); W.append(won[gi])
b = np.array(B, np.uint64); f11 = np.array(F11); w = np.array(W); ts, Fe = feat.feats(b)
print(f"{len(b)} games make the 4096 beside the 16384 and 8192; then the next 2048 {f11.mean():.4f}, the 32768 {w.mean():.4f}; tile sum at the terminal median {int(np.median(ts))}")
for nm, v in (("breaks", np.minimum(Fe["breaks"], 4)), ("corner", Fe["maxhome"]), ("empty", np.minimum(Fe["empty"], 6))):
    print(nm + ": " + "; ".join(f"{int(k)}: n {int((v == k).sum())}, next 2048 {f11[v == k].mean():.4f}, 32768 {w[v == k].mean():.4f}" for k in np.unique(v)))
ok = Fe["breaks"] <= 1; print(f"ordered terminal (0 or 1 non-monotone lines): {ok.mean():.4f} of terminals; 32768 {w[ok].mean():.4f} against {w[~ok].mean():.4f}; next 2048 {f11[ok].mean():.4f} against {f11[~ok].mean():.4f}")
def cells(v): return [(int(v) >> (4 * i)) & 15 for i in range(16)]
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
HW = pat8(0xbcde); home = np.array([any(int(x) & m == q for m, q in HW) for x in b])
for hn, hm in (("home", home), ("away", ~home)):
    v = np.minimum(Fe["breaks"], 3); print(f"{hn}: n {hm.sum()}, 32768 {w[hm].mean():.4f}; by breaks " + "; ".join(f"{int(k)}: n {int((hm & (v == k)).sum())} 32768 {w[hm & (v == k)].mean():.4f}" for k in range(4) if (hm & (v == k)).any()))
