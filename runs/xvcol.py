#!/usr/bin/env python3
"""xvcol.py (data agent 2026-11-27): the exact arrival value as a common luck column for luckfit (--common .xv).

  xvcol.py make DICT.npz LO VALUES.txt [VALUES.txt ...]
      builds a value dictionary: every line "hexboard value ..." of the files (probe outputs of blku or blkud, or data's
      chain/entry32640_sq8y.txt), keyed by the least of the 8 turns of the board. LO = the stage's first tile sum (kept in the file).
  xvcol.py calib IN.npz OUT.npz ARRIVALS.txt [BANDS]
      a calibrated dictionary: ARRIVALS.txt holds one line a game "game won x hexboard ..." (data's opt3u/arr31744.txt form: field 1 =
      won, field 3 = the arrival board). The value v of IN is replaced by the mean result of the games whose arrival value lies in the
      same of BANDS (20) equal-count value bands, joined linearly between band centres. A dictionary from a table that the live
      player does not play (u8x reads 2.5 points high at 31744) then gives a column of mean zero on the reference games.
  xvcol.py col X.out [--tr X.tr | --arr X.arr [--arrsums 31744,32640]] --dict DICT.npz [--dict DICT2.npz ...] [--wl X.wl [--wl Y.wl]]
      writes X.xv beside X.out: 33 numbers a game, as luckfit --common wants. For dictionary k the number at place 2k is
      won - V(arrival), where the arrival is the game's first board at tile sum LO or more, and 0 when the game never arrives or its
      arrival board is not in the dictionary. The arrival comes from the tracex trace X.tr, or from architecture's side file X.arr
      (G2048_ARR=31744,32640: one line a game, one 16-digit hex board per tile sum of the list, zeros when the game never gets there).
      --wl: window luck files of src/bin/repr_winluck.rs (9 luck sums a game, one per carry window): they fill the next places, 9 per
      file, as long as places are left (16 in all). The other places are 0. Prints the coverage.
      --ep FILE,FILE,...: epoch luck files of src/bin/repr_epochluck.rs (10 luck sums a game by band of the tile sum; one file per
      threshold and number of blocks K). Each --ep gives up to 10 columns, the sum over its files (columns that are 0 everywhere are
      left out). Give one --ep per file to keep the tables apart, which reads best (4.95 against 3.80 summed, 20,000 games).
      The file may be wider than 33 numbers: luckfit pairs the places two by two, whatever their count.
      --cols FILE:START:N: N columns of a text file from column START (0 = first), as they are. For src/bin/repr_xluck.rs's output
      (per-spawn luck of the last stage from a closure value file) the three luck sums are FILE:3:3.
      The window luck and the epoch luck are per-spawn lucks: their mean is zero for any player, so they may be used in every read,
      also an absolute one, and for arms that differ anywhere.

Rule of use. The column is the result less the exact table value of the arrival board. Its mean is the regret of the real player
against the table from that board on (measured -0.0027 +- 0.0015 at 32640 on 50,948 games of the old live conf), not zero. So:
 - paired reads of two arms that play the SAME conf from the arrival sum on: use it (luckfit.py A.out --pair B.out --common .xv); the
   regret is the same function in both arms and cancels;
 - arms that differ after the arrival sum: do not use that dictionary (the column would subtract the effect under test);
 - an absolute headline: read it with and without the column and say so; the column can move it by its mean times its weight."""
import sys, numpy as np

def canon(a):
    a = np.asarray(a, dtype=np.uint64); idx = np.arange(16).reshape(4, 4); g = idx; best = None
    c = [(a >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]
    for _ in range(4):
        for p in (g.flatten(), g[:, ::-1].flatten()):
            v = np.zeros(len(a), np.uint64)
            for i in range(16): v |= c[p[i]] << np.uint64(4 * i)
            best = v if best is None else np.minimum(best, v)
        g = np.rot90(g)
    return best

RS = np.zeros(65536, np.int64)
for r in range(65536): RS[r] = sum((1 << ((r >> (4 * k)) & 15)) for k in range(4) if (r >> (4 * k)) & 15)
def tsum(b): return RS[b & 0xFFFF] + RS[(b >> 16) & 0xFFFF] + RS[(b >> 32) & 0xFFFF] + RS[(b >> 48) & 0xFFFF]

if sys.argv[1] == 'make':
    out, lo = sys.argv[2], int(sys.argv[3]); B, V = [], []
    for f in sys.argv[4:]:
        for l in open(f):
            p = l.split()
            if len(p) < 2 or l.startswith('#'): continue
            try: v = float(p[1]); b = int(p[0], 16)
            except ValueError: continue
            if v == v and v >= 0: B.append(b); V.append(v)
    B = canon(np.array(B, dtype=np.uint64)); V = np.array(V, dtype=np.float32); o = np.argsort(B, kind='stable'); B, V = B[o], V[o]
    keep = np.concatenate([[True], B[1:] != B[:-1]]); spread = float(np.max(np.abs(np.maximum.reduceat(V, np.flatnonzero(keep)) - np.minimum.reduceat(V, np.flatnonzero(keep)))))
    B, V = B[keep], V[keep]; np.savez(out, boards=B, values=V, lo=lo)
    print(f"{out}: {len(B)} boards at tile sum {lo} and up, values {V.min():.4f} to {V.max():.4f}, mean {V.mean():.4f}; largest spread between turns or files of one board {spread:.6f}")
    sys.exit(0)

if sys.argv[1] == 'calib':
    d = np.load(sys.argv[2]); B, V = d['boards'], d['values']; nb = int(sys.argv[5]) if len(sys.argv) > 5 else 20; W, A = [], []
    for l in open(sys.argv[4]):
        p = l.split()
        if len(p) >= 4: W.append(int(p[1])); A.append(int(p[3], 16))
    W = np.array(W, float); c = canon(np.array(A, dtype=np.uint64)); j = np.searchsorted(B, c); j[j >= len(B)] = 0; hit = B[j] == c; v = V[j[hit]]; w = W[hit]
    qs = np.quantile(v, np.linspace(0, 1, nb + 1)); bn = np.clip(np.searchsorted(qs, v, side='right') - 1, 0, nb - 1)
    xs = np.array([v[bn == i].mean() for i in range(nb) if (bn == i).any()]); ys = np.array([w[bn == i].mean() for i in range(nb) if (bn == i).any()])
    ns = np.array([float((bn == i).sum()) for i in range(nb) if (bn == i).any()]); o = np.argsort(xs); xs, ys, ns = xs[o], ys[o], ns[o]
    # monotone by pooling adjacent violators (keeps the weighted mean, so the calibrated value has the real mean on the reference games)
    blocks = [[ys[i], ns[i], 1] for i in range(len(ys))]; i = 0
    while i + 1 < len(blocks):
        if blocks[i][0] > blocks[i + 1][0]:
            a, b = blocks[i], blocks[i + 1]; blocks[i:i + 2] = [[(a[0] * a[1] + b[0] * b[1]) / (a[1] + b[1]), a[1] + b[1], a[2] + b[2]]]; i = max(i - 1, 0)
        else: i += 1
    ys = np.concatenate([[b[0]] * b[2] for b in blocks])
    # a step map on the band edges (the band of a value is the band its games were counted in), so the mean is kept exactly
    ub = np.unique(bn)[o]; lut = np.full(nb, np.nan); lut[ub] = ys
    for i in range(1, nb):
        if lut[i] != lut[i]: lut[i] = lut[i - 1]
    for i in range(nb - 2, -1, -1):
        if lut[i] != lut[i]: lut[i] = lut[i + 1]
    step = lambda x: lut[np.clip(np.searchsorted(qs, x, side='right') - 1, 0, nb - 1)]
    V2 = step(V).astype(np.float32); np.savez(sys.argv[3], boards=B, values=V2, lo=int(d['lo']))
    print(f"{sys.argv[3]}: {len(B)} boards; calibrated on {int(hit.sum())} of {len(W)} arrivals: value {v.mean():.4f} -> {step(v).mean():.4f}, real {w.mean():.4f}; map " + ", ".join(f"{a:.3f}->{b:.3f}" for a, b in zip(xs[::4], ys[::4])))
    sys.exit(0)

assert sys.argv[1] == 'col'
outf = sys.argv[2]; tr = sys.argv[sys.argv.index('--tr') + 1] if '--tr' in sys.argv else outf[:-4] + '.tr'
arrf = sys.argv[sys.argv.index('--arr') + 1] if '--arr' in sys.argv else None
arrsums = [int(x) for x in (sys.argv[sys.argv.index('--arrsums') + 1] if '--arrsums' in sys.argv else '31744,32640').split(',')]
dicts = [np.load(sys.argv[i + 1]) for i, a in enumerate(sys.argv) if a == '--dict']
wls = [np.loadtxt(sys.argv[i + 1], ndmin=2)[:, :9] for i, a in enumerate(sys.argv) if a == '--wl']
eps = [sum(np.loadtxt(f, ndmin=2)[:, :10] for f in sys.argv[i + 1].split(',')) for i, a in enumerate(sys.argv) if a == '--ep']
raws = [(lambda q: np.loadtxt(q[0], ndmin=2)[:, int(q[1]):int(q[1]) + int(q[2])])(sys.argv[i + 1].rsplit(':', 2)) for i, a in enumerate(sys.argv) if a == '--cols']
Z = np.loadtxt(outf, ndmin=2)[:, 0]
if arrf: AR = np.array([[int(w, 16) for w in l.split()] for l in open(arrf)], dtype=np.uint64); assert len(AR) == len(Z), f"{arrf} holds {len(AR)} games, {outf} {len(Z)}"
elif dicts:
    a = np.memmap(tr, dtype='<u8', mode='r'); z = np.flatnonzero(a == 0); starts = np.concatenate([[0], z[:-1] + 1])
    assert len(z) == len(Z), f"{tr} holds {len(z)} games, {outf} {len(Z)}"
cols = []; msg = []
for k, d in enumerate(dicts):
    lo = int(d['lo']); B, V = d['boards'], d['values']; arr = np.zeros(len(Z), np.uint64); has = np.zeros(len(Z), bool)
    if arrf: arr = AR[:, arrsums.index(lo)].copy(); has = arr != 0
    else:
      for g, (s, e) in enumerate(zip(starts, z)):
        w = np.array(a[max(s, e - 2200):e]); i = np.flatnonzero(tsum(w) >= lo)   # 2,200 words = 1,100 moves: enough for a stage from 30720 on
        if len(i): arr[g] = w[i[0]]; has[g] = True
    c = canon(arr[has]); j = np.searchsorted(B, c); j[j >= len(B)] = 0; hit = B[j] == c
    col = np.zeros(has.sum()); col[hit] = Z[has][hit] - V[j[hit]]; full = np.zeros(len(Z)); full[has] = col; cols.append(full)
    msg.append(f"{lo}: {int(has.sum())} arrive, {int(hit.sum())} in the dictionary ({100 * hit.mean():.2f}%), mean column {col[hit].mean():+.5f}")
for wl in wls:
    assert len(wl) == len(Z), f"a window luck file holds {len(wl)} games, {outf} {len(Z)}"
    for j in range(9): cols.append(wl[:, j])
    msg.append(f"window luck: 9 columns, sd {wl.std(0).mean():.4f}")
for ep in eps:
    assert len(ep) == len(Z), f"an epoch luck file holds {len(ep)} games, {outf} {len(Z)}"
    for j in range(10):
        if ep[:, j].std() > 0: cols.append(ep[:, j])
    msg.append(f"epoch luck: 10 columns, sd of the sum {ep.sum(1).std():.4f}, mean {ep.sum(1).mean():+.5f}")
for rw in raws:
    assert len(rw) == len(Z), f"a --cols file holds {len(rw)} games, {outf} {len(Z)}"
    for j in range(rw.shape[1]):
        if rw[:, j].std() > 0: cols.append(rw[:, j])
    msg.append(f"{rw.shape[1]} more columns, mean of their sum {rw.sum(1).mean():+.5f}")
X = np.zeros((len(Z), max(33, 2 * len(cols) + 1)))
for i, c in enumerate(cols): X[:, 2 * i] = c
np.savetxt(outf[:-4] + '.xv', X, fmt='%.6g'); msg.append(f"{len(cols)} columns")
print(f"{outf[:-4]}.xv: {len(Z)} games | " + " | ".join(msg))
