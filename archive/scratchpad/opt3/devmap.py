# data agent 2026-11-26 16:00: per-state deviation map of a policy iteration (args: DIR I [TOP]). From the gain dumps SB (exact leaf,
# strict stops) and A (layout leaf fitted on the live player's real outcomes at 31744) and the boards of A (FREE_BOARDDUMP): the live-move
# states where the best other move beats the live move by more than 0.01 in Q_L under both leaves, with the same alternative. Weight =
# reach (policy weight from the roots) x the smaller of the two gaps. Not a certificate: Q_L counts cut subtrees at 0 on both sides.
# Writes itI_devmap.npz (all such states) and itI_devmap.txt (sums by stage and tile sum band, the TOP heaviest boards with moves).
# Moves: L/R/U/D on the printed board (cell i = nibble i, row = i // 4, column = i % 4; L toward column 0, U toward row 0).
import numpy as np, sys
D, I = sys.argv[1], sys.argv[2]; TOP = int(sys.argv[3]) if len(sys.argv) > 3 else 20
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
la = np.fromfile(f'{D}/it{I}A_gain.bin', dtype=dt); bd = np.fromfile(f'{D}/it{I}A_boards.bin', dtype=np.dtype([('k','<u8'),('b','<u8')]))
assert len(bd) == len(la) and (bd['k'] == la['k']).all(), 'board dump out of step'
o = np.argsort(la['k'], kind='stable'); la = la[o]; brd = bd['b'][o]; del bd, o
sb = np.fromfile(f'{D}/it{I}SB_gain.bin', dtype=dt); sb = sb[np.argsort(sb['k'], kind='stable')]
assert (sb['k'] == la['k']).all() and (sb['p'] == la['p']).all(), 'closures differ'
w = sb['w'].astype(np.float64); lv = ((sb['f'] & 1) == 1) & (w > 0)
gE = (sb['qa'] - sb['ql']).astype(np.float64); gA = (la['qa'] - la['ql']).astype(np.float64)
sel = lv & (sb['a'] != 0) & (sb['a'] == la['a']) & (gE > 0.01) & (gA > 0.01); g = np.minimum(gE, gA)
k15 = np.zeros(len(sb), np.int8); small = np.zeros(len(sb), np.int32)
for i in range(16):
    x = ((sb['k'] >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int32); k15 += (x == 15); small += np.where((x > 0) & (x < 15), np.left_shift(1, np.minimum(x, 14)), 0); del x
ts = small + np.where(k15 == 4, 30720, 28672); del small
idx = np.flatnonzero(sel); sc = w[idx] * g[idx]; idx = idx[np.argsort(-sc)]; sc = w[idx] * g[idx]
np.savez(f'{D}/it{I}_devmap.npz', key=sb['k'][idx], board=brd[idx], alt=sb['a'][idx], live=sb['p'][idx], gapE=gE[idx].astype('f4'), gapA=gA[idx].astype('f4'), reach=w[idx].astype('f4'), tsum=ts[idx], walls=k15[idx])
# 2048 moves in Python for the printed boards
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
def line(v):
    t = [x for x in v if x]; out = []; j = 0
    while j < len(t):
        if j + 1 < len(t) and t[j] == t[j + 1]: out.append(t[j] + 1); j += 2
        else: out.append(t[j]); j += 1
    return out + [0] * (4 - len(out))
def mv(b, d):
    c = cells(b); n = [0] * 16
    for r in range(4):
        if d in 'LR': idxs = [4 * r + j for j in range(4)]
        else: idxs = [4 * j + r for j in range(4)]
        if d in 'RD': idxs = idxs[::-1]
        for p, v in zip(idxs, line([c[p] for p in idxs])): n[p] = v
    return pack(n)
def syms(c):
    g = [[c[4 * r + q] for q in range(4)] for r in range(4)]; out = []
    for _ in range(4):
        g = [list(x) for x in zip(*g[::-1])]; out.append(g); out.append([row[::-1] for row in g])
    return [pack([v for row in h for v in row]) for h in out]
def key(b): return min(syms([15 if v >= 11 else v for v in cells(b)]))
def dirs(b, m):
    lg = [d for d in 'LRUD' if mv(b, d) != b]; dk = sorted(set(key(mv(b, d)) for d in lg))
    return ''.join(d for d in lg if (m >> dk.index(key(mv(b, d)))) & 1)
def show(b): c = cells(b); return ' / '.join(' '.join(f'{(1 << v) if v else 0:5d}' for v in c[4 * r:4 * r + 4]) for r in range(4))
L = []; P = lambda s: L.append(s)
P(f'iteration {I}: {int(lv.sum())} live-move states with reach; deviations (Q_L of the same best alternative above the live move by more than 0.01 under both leaves): {len(idx)}, reach {w[idx].sum():.4f} visits a root, reach x smaller gap {100 * sc.sum():.3f} points')
for nm, s in [('free11 (16384 8192 4096, no 2048)', k15[idx] == 3), ('free12', k15[idx] == 4)]:
    P(f'  {nm}: {int(s.sum())} states, reach {w[idx][s].sum():.4f}, reach x gap {100 * sc[s].sum():.3f} points')
for lo, hi in [(28672, 30464), (30464, 30720), (30720, 31232), (31232, 31714), (31714, 31744)]:
    s = (ts[idx] >= lo) & (ts[idx] < hi); P(f'  tile sums {lo} to {hi - 1}: {int(s.sum())} states, reach x gap {100 * sc[s].sum():.3f} points ({sc[s].sum() / max(sc.sum(), 1e-30):.3f})')
k1 = max(1, len(idx) // 100); P(f'  the top 1% ({k1} states) carry {sc[:k1].sum() / max(sc.sum(), 1e-30):.3f}, the top {TOP} {sc[:TOP].sum() / max(sc.sum(), 1e-30):.3f}')
P(f'the {TOP} heaviest (rank, board hex, tile sum, walls, reach, gap exact, gap layout, live move, better move, board rows):')
for r, j in enumerate(idx[:TOP]):
    b = int(brd[j]); P(f'{r + 1:3d} {b:016x} {ts[j]} {"free11" if k15[j] == 3 else "free12"} reach {w[j]:.3e} gapE {gE[j]:.4f} gapA {gA[j]:.4f} live {dirs(b, int(sb["p"][j]))} better {dirs(b, int(sb["a"][j]))} | {show(b)}')
open(f'{D}/it{I}_devmap.txt', 'w').write('\n'.join(L) + '\n'); print('\n'.join(L[:12])); print(f'  map {D}/it{I}_devmap.npz, list {D}/it{I}_devmap.txt')
