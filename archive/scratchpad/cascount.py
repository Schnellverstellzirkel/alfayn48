#!/usr/bin/env python3
"""Count, on whole-player traces (board, afterstate, board, ... , 0 between games), the first afterstate per game
where blku::doubled_t(b, dup, target) fires inside a table's window (a 16384 on the board, the target tile absent,
tile sum >= lo), and whether the target tile is made later in the same game. Analysis only."""
import sys, numpy as np, collections
CASES = [(7, 11, 28928, 'st11k/st11j'), (8, 12, 26880, 'st12i'), (9, 13, 23552, 'st13c'), (10, 15, 30720, 'uni6x/uni8q/sq8y')]
files = sys.argv[1:]
tot = {c[3]: [0, 0] for c in CASES}
shapes = {c[3]: collections.Counter() for c in CASES}
fails = {c[3]: [] for c in CASES}
for f in files:
    a = np.fromfile(f, dtype='<u8')
    z = np.where(a == 0)[0]
    starts = np.concatenate([[0], z[:-1] + 1])
    for s, e in zip(starts, z):
        g = a[s:e]
        nib = ((g[:, None] >> (4 * np.arange(16, dtype=np.uint64))) & 15).astype(np.int64)
        cnt = np.zeros((len(g), 16), dtype=np.int64)
        for v in range(16):
            cnt[:, v] = (nib == v).sum(1)
        ts = np.where(nib > 0, 1 << nib, 0).sum(1)
        for dup, tgt, lo, name in CASES:
            ok = np.zeros(len(g), dtype=bool)
            for w in range(dup, tgt):
                c = cnt[:, w] == 2
                for u in range(w + 1, tgt):
                    c &= cnt[:, u] == 1
                ok |= c
            ok &= (cnt[:, 14] >= 1) & (ts >= lo)
            if tgt < 15:
                ok &= cnt[:, tgt] == 0
            ok[0::2] = False   # afterstates only (odd entries)
            idx = np.where(ok)[0]
            if len(idx) == 0:
                continue
            i = idx[0]
            made = (cnt[i + 1:, tgt] >= 1).any()
            tot[name][0] += 1
            b = int(g[i]); wv = min(w for w in range(dup, tgt) if cnt[i, w] == 2)
            cells = [[((b >> (4 * (4 * r + c))) & 15) for c in range(4)] for r in range(4)]
            pat = [[v if v >= wv and v < 15 else 0 for v in row] for row in cells]
            ims = []
            for t in range(8):
                q = pat
                if t & 4: q = [list(x) for x in zip(*q)]
                if t & 1: q = [row[::-1] for row in q]
                if t & 2: q = q[::-1]
                ims.append(tuple(tuple(r) for r in q))
            shapes[name][(wv, max(ims))] += 1
            tot[name][1] += int(made)
            if not made:
                fails[name].append(int(g[i]))
for dup, tgt, lo, name in CASES:
    n, m = tot[name]
    print(f"{name}: dup {dup} target {tgt} from {lo}: shortcut fired in {n} games, target made after it in {m}"
          f" ({100 * m / max(n, 1):.2f}%), failed {n - m}")
    for (wv, sh), k in shapes[name].most_common(6):
        print(f"   {k:5d}  w={wv}  " + ' / '.join(' '.join(f"{v:2d}" for v in r) for r in sh))
    for b in fails[name][:12]:
        rows = [' '.join(f"{(b >> (4 * (4 * r + c))) & 15:2d}" for c in range(4)) for r in range(4)]
        print('   ' + ' / '.join(rows))
