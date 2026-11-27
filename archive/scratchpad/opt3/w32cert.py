# data agent 2026-11-27 02:58: pass A I of the after-31744 PI (args: DIR I [TAG], TAG A by default, S for the strict run of w32pi_S.sh;
# without a board dump the dead mass is skipped). Joins the gain dump (27 B: key, alt, played, flags, Q_L alt,
# Q_L played, Q_U played, reach w) with the board dump (16 B: key, board, same order) and the live chooser of each key (blist SRC and TABLE).
# (1) One-step dead mass: for each decision state, w times the probability that the spawn after its played move leaves a board with no
#     legal move (only an afterstate with one empty cell can die); split by chooser and 64-sum band. Its total checks the closure's dead mass.
# (2) Certified overrides (live move, Q_L alt > Q_U played): count and proven win points 100 * sum w (Q_L alt - Q_U played), relative to the
#     closure's played policy and the second-2048 leaf at 1; also with the margin less 0.0003 (the leaf at 0.9997, 3 losses in 9,075 games).
# Choosers: u8m_CD (table 1, code 1 to 3), sq8y (table 0, code 1 to 3), envelope (code 6), ENVUM veto (12), search (0), frame (5), other, f94 stand-in.
import sys, glob, os, re, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from w32share import key, mv, u
D, I = sys.argv[1], sys.argv[2]; TAG = sys.argv[3] if len(sys.argv) > 3 else 'A'; HASB = os.path.exists(f'{D}/it{I}{TAG}_boards.bin')
def load_choosers(D):
    ks, cs, hs = [], [], []
    for f in sorted(glob.glob(f'{D}/blist*_*.txt')):
        t = open(f, 'rb').read().split(); bd = np.array([int(x, 16) for x in t[2::8]], dtype=np.uint64)
        mvv, msk, src, tab = [np.array(t[j::8], dtype=np.int64) for j in (3, 4, 6, 7)]; del t
        ch = np.full(len(bd), 6, np.uint8)   # other
        ch[(tab == 1) & (src >= 1) & (src <= 3)] = 0; ch[(tab == 0) & (src >= 1) & (src <= 3)] = 1; ch[src == 6] = 2; ch[src == 12] = 3; ch[src == 0] = 4; ch[src == 5] = 5; ch[mvv == 9] = 8
        hold = (msk != 0).astype(np.uint8); mf = f[:-4] + '.miss'
        if os.path.exists(mf):
            mb = np.unique(np.array([int(x, 16) for x in re.findall(rb'msmiss ([0-9a-f]{16}) ', open(mf, 'rb').read())], dtype=np.uint64))
            if len(mb): j = np.searchsorted(mb, bd); j[j >= len(mb)] = 0; hold[mb[j] == bd] = 0
        else: hold[:] = 2
        ks.append(key(bd)); cs.append(ch); hs.append(hold); del bd
    k = np.concatenate(ks); ch = np.concatenate(cs); ho = np.concatenate(hs); del ks, cs, hs
    o = np.argsort(k, kind='stable'); k = k[o]; first = np.ones(len(k), bool); first[1:] = k[1:] != k[:-1]; o = o[first]
    return k[first], ch[o], ho[o]
CHN = ['u8m_CD', 'sq8y', 'envelope', 'ENVUM veto', 'search', 'frame', 'other', 'f94 stand-in', 'no move (dead)']
BK, BC, BH = load_choosers(D); print(f'{len(BK)} live keys', flush=True)
gd = np.memmap(f'{D}/it{I}{TAG}_gain.bin', mode='r', dtype=np.dtype([('k', '<u8'), ('alt', 'u1'), ('pl', 'u1'), ('fl', 'u1'), ('qa', '<f4'), ('ql', '<f4'), ('qu', '<f4'), ('w', '<f4')]))
bdm = np.memmap(f'{D}/it{I}{TAG}_boards.bin', mode='r', dtype=np.dtype([('k', '<u8'), ('b', '<u8')])) if HASB else None; assert bdm is None or len(gd) == len(bdm)
NB = 24; NC = len(CHN)   # bands of 64 from 31744 (the last band holds 33216 and up)
A = {n: np.zeros((NB, NC)) for n in ['reach', 'dead', 'ncert', 'pts', 'pts3', 'held']}
LSB = np.array([-1] + [(x & -x).bit_length() - 1 for x in range(1, 256)], dtype=np.int64)
HP = [(r, c) for r in range(4) for c in range(3)]; VP = [(r, c) for r in range(3) for c in range(4)]
def nib(b, i): return (b >> u(4 * i)) & u(15)
CH = 2000000
for s0 in range(0, len(gd), CH):
    g = np.array(gd[s0:s0 + CH]); k = g['k']; w = g['w'].astype(np.float64); n = len(g)
    if HASB: bb = np.array(bdm[s0:s0 + CH]); assert (g['k'] == bb['k']).all(), 'dumps out of order'; b = bb['b']
    small = np.zeros(n, np.int64); n15 = np.zeros(n, np.int64)
    for i in range(16): x = nib(k, i).astype(np.int64); n15 += x == 15; small += np.where((x > 0) & (x < 15), np.left_shift(1, np.minimum(x, 14)), 0)
    ts = small + 30720; band = np.clip((ts - 31744) // 64, 0, NB - 1)
    lv = (g['fl'] & 1) == 1; j = np.searchsorted(BK, k); j[j >= len(BK)] = 0; f = BK[j] == k
    ch = np.where(lv & f, BC[j], 7).astype(np.int64); held = np.where(lv & f, BH[j] == 1, False)
    pd = np.zeros(len(g)); good = np.ones(len(g), bool); one = np.zeros(len(g), bool)
    if HASB:
     # the played afterstate on the dumped board: rank naming over the distinct afterstate keys of the legal moves
     aft = np.stack([mv(b, d) for d in range(4)]); leg = aft != b[None, :]; ak = np.stack([np.where(leg[d], key(aft[d]), u(0xFFFFFFFFFFFFFFFF)) for d in range(4)])
     srt = np.sort(ak, 0); dist = np.ones_like(srt, dtype=bool); dist[1:] = srt[1:] != srt[:-1]; dist &= srt != u(0xFFFFFFFFFFFFFFFF)
     r = LSB[g['pl'].astype(np.int64)]   # the lowest allowed rank (the solver plays it)
     rank = np.cumsum(dist, 0) - 1; tgt = np.full(n, u(0)); okr = np.zeros(n, bool)
     for q in range(4): m = dist[q] & (rank[q] == r); tgt = np.where(m, srt[q], tgt); okr |= m
     hit = leg & (ak == tgt[None, :]); dmv = np.argmax(hit, 0); a = aft[dmv, np.arange(n)]; good = okr & hit.any(0)
     emp = np.stack([nib(a, i) == u(0) for i in range(16)]); ne = emp.sum(0); one = good & (ne == 1)
     pd = np.zeros(n)
     if one.any():
         aa = a[one]; cell = np.argmax(emp[:, one], 0).astype(np.uint64)
         for t, pr in [(1, 0.9), (2, 0.1)]:
             c = aa | (u(t) << (u(4) * cell)); pair = np.zeros(len(aa), bool)
             for (rr, cc) in HP: pair |= nib(c, 4 * rr + cc) == nib(c, 4 * rr + cc + 1)
             for (rr, cc) in VP: pair |= nib(c, 4 * rr + cc) == nib(c, 4 * rr + cc + 4)
             pd[np.flatnonzero(one)[~pair]] += pr
    cert = lv & (g['alt'] != 0) & (g['qa'] > g['qu']); mg = (g['qa'].astype(np.float64) - g['qu']); mg3 = np.maximum(mg - 0.0003, 0)
    for name, val in [('reach', w), ('dead', w * pd), ('ncert', cert.astype(np.float64)), ('pts', np.where(cert, 100 * w * mg, 0)), ('pts3', np.where(cert, 100 * w * mg3, 0)), ('held', np.where(held, w, 0))]:
        np.add.at(A[name], (band, ch), val)
    print(f'chunk {s0 // CH}: {n} states, {(~good).sum()} without the played move found, {one.sum()} afterstates with one empty cell', flush=True)
R = A['reach'].sum(); print(f'\npass A {I}: {len(gd)} decision states, reach {R:.2f} decisions a root game; one-step dead mass {A["dead"].sum():.4f} (the closure prints its own dead mass)')
print(f'u8m_CD holds the board on {A["held"].sum() / R:.4f} of reach')
print(f'certified overrides {int(A["ncert"].sum())}: {A["pts"].sum():.4f} win points (leaf 1), {A["pts3"].sum():.4f} with the margin less 0.0003 (leaf 0.9997)')
print('\nby chooser: reach share, dead mass, certified count, points (leaf 1), points (leaf 0.9997)')
for c in range(NC):
    if A['reach'][:, c].sum() == 0: continue
    print(f'  {CHN[c]:16s} reach {A["reach"][:, c].sum() / R:.4f}  dead {A["dead"][:, c].sum():.4f}  certs {int(A["ncert"][:, c].sum()):7d}  points {A["pts"][:, c].sum():.4f}  {A["pts3"][:, c].sum():.4f}')
print('\nby 64-sum band: reach share, sq8y share of the band, dead mass (all; after sq8y moves), certified count, points (leaf 1; leaf 0.9997; of them sq8y)')
for bnd in range(NB):
    rr = A['reach'][bnd].sum()
    if rr == 0: continue
    lo = 31744 + 64 * bnd; hi = '+' if bnd == NB - 1 else f' to {lo + 63}'
    print(f'  {lo}{hi}: reach {rr / R:.4f}, sq8y {A["reach"][bnd, 1] / rr:.3f}, dead {A["dead"][bnd].sum():.4f} ({A["dead"][bnd, 1].sum():.4f}), certs {int(A["ncert"][bnd].sum())}, '
          f'points {A["pts"][bnd].sum():.4f} {A["pts3"][bnd].sum():.4f} (sq8y {A["pts"][bnd, 1]:.4f})')
z = slice(8, 16)   # 32256 to 32767
print(f'\n32256 to 32767: reach {A["reach"][z].sum() / R:.4f} of the window, sq8y {A["reach"][z, 1].sum() / A["reach"][z].sum():.3f} of it; dead mass {A["dead"][z].sum():.4f} of {A["dead"].sum():.4f} '
      f'(after sq8y moves {A["dead"][z, 1].sum():.4f}, after any live move u8m_CD did not give {A["dead"][z, 1:].sum() - A["dead"][z, 7].sum():.4f}, after f94 stand-in moves {A["dead"][z, 7].sum():.4f}); '
      f'certified there {int(A["ncert"][z].sum())}, {A["pts"][z].sum():.4f} points ({A["pts3"][z].sum():.4f} at leaf 0.9997), on sq8y moves {int(A["ncert"][z, 1].sum())}, {A["pts"][z, 1].sum():.4f} points')
np.savez(f'{D}/it{I}{TAG}_cert_split.npz', **A)
