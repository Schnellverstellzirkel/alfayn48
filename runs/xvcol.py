#!/usr/bin/env python3
"""xvcol.py (data agent 2026-11-27): the exact arrival value as a common luck column for luckfit (--common .xv).

  xvcol.py make DICT.npz LO VALUES.txt [VALUES.txt ...]
      builds a value dictionary: every line "hexboard value ..." of the files (probe outputs of blku or blkud, or data's
      chain/entry32640_sq8y.txt), keyed by the least of the 8 turns of the board. LO = the stage's first tile sum (kept in the file).
  xvcol.py col X.out [--tr X.tr | --arr X.arr [--arrsums 31744,32640]] --dict DICT.npz [--dict DICT2.npz ...] [--wl X.wl [--wl Y.wl]]
      writes X.xv beside X.out: 33 numbers a game, as luckfit --common wants. For dictionary k the number at place 2k is
      won - V(arrival), where the arrival is the game's first board at tile sum LO or more, and 0 when the game never arrives or its
      arrival board is not in the dictionary. The arrival comes from the tracex trace X.tr, or from architecture's side file X.arr
      (G2048_ARR=31744,32640: one line a game, one 16-digit hex board per tile sum of the list, zeros when the game never gets there).
      --wl: window luck files of src/bin/repr_winluck.rs (9 luck sums a game, one per carry window): they fill the next places, 9 per
      file, as long as places are left (16 in all). The other places are 0. Prints the coverage.
      --ep FILE,FILE,...: epoch luck files of src/bin/repr_epochluck.rs (10 luck sums a game by band of the tile sum; one file per
      number of blocks K). They are summed over the files and fill the next 10 places.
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

assert sys.argv[1] == 'col'
outf = sys.argv[2]; tr = sys.argv[sys.argv.index('--tr') + 1] if '--tr' in sys.argv else outf[:-4] + '.tr'
arrf = sys.argv[sys.argv.index('--arr') + 1] if '--arr' in sys.argv else None
arrsums = [int(x) for x in (sys.argv[sys.argv.index('--arrsums') + 1] if '--arrsums' in sys.argv else '31744,32640').split(',')]
dicts = [np.load(sys.argv[i + 1]) for i, a in enumerate(sys.argv) if a == '--dict']
wls = [np.loadtxt(sys.argv[i + 1], ndmin=2)[:, :9] for i, a in enumerate(sys.argv) if a == '--wl']
eps = [sum(np.loadtxt(f, ndmin=2)[:, :10] for f in sys.argv[i + 1].split(',')) for i, a in enumerate(sys.argv) if a == '--ep']
Z = np.loadtxt(outf, ndmin=2)[:, 0]
if arrf: AR = np.array([[int(w, 16) for w in l.split()] for l in open(arrf)], dtype=np.uint64); assert len(AR) == len(Z), f"{arrf} holds {len(AR)} games, {outf} {len(Z)}"
elif dicts:
    a = np.memmap(tr, dtype='<u8', mode='r'); z = np.flatnonzero(a == 0); starts = np.concatenate([[0], z[:-1] + 1])
    assert len(z) == len(Z), f"{tr} holds {len(z)} games, {outf} {len(Z)}"
X = np.zeros((len(Z), 33)); msg = []
for k, d in enumerate(dicts):
    lo = int(d['lo']); B, V = d['boards'], d['values']; arr = np.zeros(len(Z), np.uint64); has = np.zeros(len(Z), bool)
    if arrf: arr = AR[:, arrsums.index(lo)].copy(); has = arr != 0
    else:
      for g, (s, e) in enumerate(zip(starts, z)):
        w = np.array(a[max(s, e - 2200):e]); i = np.flatnonzero(tsum(w) >= lo)   # 2,200 words = 1,100 moves: enough for a stage from 30720 on
        if len(i): arr[g] = w[i[0]]; has[g] = True
    c = canon(arr[has]); j = np.searchsorted(B, c); j[j >= len(B)] = 0; hit = B[j] == c
    col = np.zeros(has.sum()); col[hit] = Z[has][hit] - V[j[hit]]; X[has, 2 * k] = col
    msg.append(f"{lo}: {int(has.sum())} arrive, {int(hit.sum())} in the dictionary ({100 * hit.mean():.2f}%), mean column {col[hit].mean():+.5f}")
place = 2 * len(dicts)
for wl in wls:
    assert len(wl) == len(Z), f"a window luck file holds {len(wl)} games, {outf} {len(Z)}"
    for j in range(9):
        if place <= 32: X[:, place] = wl[:, j]; place += 2
    msg.append(f"window luck: 9 columns, sd {wl.std(0).mean():.4f}")
for ep in eps:
    assert len(ep) == len(Z), f"an epoch luck file holds {len(ep)} games, {outf} {len(Z)}"
    for j in range(10):
        if place <= 32: X[:, place] = ep[:, j]; place += 2
    msg.append(f"epoch luck: 10 columns, sd of the sum {ep.sum(1).std():.4f}, mean {ep.sum(1).mean():+.5f}")
np.savetxt(outf[:-4] + '.xv', X, fmt='%.6g')
print(f"{outf[:-4]}.xv: {len(Z)} games | " + " | ".join(msg))
