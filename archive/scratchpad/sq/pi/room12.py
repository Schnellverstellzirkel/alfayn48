# room12.py (Lean 2026-11-27, coordinator): the room upstream of 30720 on the base traces (12,000 traced live games from empty, the
# 11-24 player, the only traces from empty on disk). Per game: the st12i entry (first board to move with tile sum 26880 or more that
# holds 16384 and 8192 and no 4096), the 30720 arrival (first board to move with sum 30720 or more holding 16384, 8192 and 4096), the
# next 2048 after it (a later board holding 16384, 8192, 4096 and 2048) and the 32768 win (.out). Arrival order: non-monotone lines
# and the largest tile in a corner (feat.py).
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
T = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_'; rows = []
def bits(x):  # per board: tile sum and a bitmask of the tiles 2048 (1), 4096 (2), 8192 (4), 16384 (8) present
    s = np.zeros(len(x), np.int32); f = np.zeros(len(x), np.uint8)
    for i in range(16):
        e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int32); s += np.where(e > 0, np.left_shift(1, e), 0); f |= np.where((e >= 11) & (e <= 14), np.left_shift(1, np.clip(e - 11, 0, 3)), 0).astype(np.uint8)
    return s, f
for k in (1, 2, 3):   # per game (memory stays small: the 4 GB first version was killed at its cap)
    d = np.memmap(f'{T}{k}.tr', dtype='<u8', mode='r'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(f'{T}{k}.out')]
    for gi in range(len(z)):
        x = np.asarray(d[st[gi]:z[gi]])[0::2]; s, f = bits(x)
        def first(m): i = np.flatnonzero(m); return int(i[0]) if len(i) else -1
        e12 = first((s >= 26880) & (f & 12 == 12) & (f & 2 == 0)); a30 = first((s >= 30720) & (f & 14 == 14)); f11 = first(f & 15 == 15)
        rows.append((e12 >= 0, a30 >= 0, f11 >= 0, won[gi], int(x[a30]) if a30 >= 0 else 0))
R = np.array([r[:4] for r in rows]); B = np.array([r[4] for r in rows], np.uint64); n = len(R)
E, A, F, W = R[:, 0], R[:, 1], R[:, 2], R[:, 3]
print(f"{n} games; st12i entry {E.sum()}, 30720 arrival {A.sum()}, next 2048 after it {F.sum()}, 32768 won {W.sum()}")
print(f"lost between the st12i entry and the 30720 arrival: {int((E & ~A).sum())} of {E.sum()} entries ({(E & ~A).sum() / E.sum():.4f}); lost after the arrival: {int((A & ~W).sum())} ({(A & ~W).sum() / A.sum():.4f} of arrivals), of them before the next 2048 {int((A & ~F).sum())}")
ts, Fe = feat.feats(B[A]); br, cor = Fe["breaks"], Fe["maxhome"]; dis = (br >= 2) | (cor == 0); f, w = F[A], W[A]
print(f"30720 arrivals: {A.sum()}, disordered (2+ non-monotone lines or the largest tile off its corner) {dis.sum()} ({dis.mean():.4f}); 2+ lines {np.mean(br >= 2):.4f}, off corner {np.mean(cor == 0):.4f}")
for name, m in (("ordered", ~dis), ("disordered", dis)):
    print(f"  {name:10s}: n {m.sum()}, next 2048 {f[m].mean():.4f} +- {np.sqrt(f[m].mean() * (1 - f[m].mean()) / max(m.sum(), 1)):.4f}, 32768 {w[m].mean():.4f} +- {np.sqrt(w[m].mean() * (1 - w[m].mean()) / max(m.sum(), 1)):.4f}")
for k in range(0, 8):
    m = br == k
    if m.sum(): print(f"  breaks {k}: n {m.sum()}, next 2048 {f[m].mean():.4f}, 32768 {w[m].mean():.4f}")
gap = dis.mean() * (w[~dis].mean() - w[dis].mean()) * A.mean(); print(f"room if disordered arrivals won like ordered ones: {100 * gap:.2f} points of all games (an upper bound on what order at arrival is worth; it is a correlation)")
