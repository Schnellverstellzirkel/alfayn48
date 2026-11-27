# techniques agent A, 2026-11-21: where the empty cells sit in the 2048 and 1024 builds (labels 2 and 3 of mx_cmp2.py).
# Per board to move: empty cells, empty cells next to a chain tile (rank 11 and up, 4-neighbour), empty cells elsewhere,
# and whether the 4 largest tiles form the 2x2 corner block. Split by player and by the game's outcome (32768 made or not).
import sys, glob; sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad')
import numpy as np, mx_cmp2 as X
ADJ = X.ADJ.astype(np.int32); TH = int(sys.argv[1]) if len(sys.argv) > 1 else 11
def run(files):
    acc = {}
    for f in files:
        for d in X.chunks(f, 100):
            z = np.flatnonzero(d == 0); ng = len(z); st = np.r_[0, z[:-1] + 1]; lens = z - st
            gid = np.repeat(np.arange(ng), lens + 1); pos = np.arange(len(d)) - st[gid]
            cells = ((d[:, None] >> X.SH) & np.uint64(15)).astype(np.uint8); ts = X.POW[cells].sum(axis=1); mx = cells.max(axis=1)
            won = cells[z - 1].max(axis=1) >= 15; nz = d != 0
            isb = nz & (pos % 2 == 0) & (pos < lens[gid] - 1) & (mx == 14); bi = np.flatnonzero(isb); xi = bi + 1
            cb, cx = cells[bi], cells[xi]; created = np.zeros(len(bi), np.int8)
            for r in range(2, 16): created[(cx == r).sum(axis=1) > (cb == r).sum(axis=1)] = r
            tsx = ts[xi]; entry = np.zeros(len(bi), np.int8)
            for r, e in X.ENTRY.items(): entry[(created == r) & (tsx >= e) & (tsx < 32768 - (1 << (r - 1)))] = r
            eg = gid[bi]; isent = entry > 0; cum = np.cumsum(isent) - isent
            first = np.r_[True, eg[1:] != eg[:-1]]; base = np.maximum.accumulate(np.where(first, cum, 0)); label = np.minimum(cum - base, 7)
            emp = cb == 0; chain = cb >= TH
            nextc = emp & ((chain.astype(np.int32) @ ADJ) > 0)
            blk = X.cls(X.topk(X.canon(cb), 4), X.CL4) == 2
            for lab in (2, 3):
                m = label == lab
                for w in (0, 1):
                    k = m & (won[eg] == w)
                    a = acc.setdefault((lab, w), [[], [], [], []])
                    # per game means, so the error bar is over games
                    g = eg[k]
                    if not len(g): continue
                    u, inv = np.unique(g, return_inverse=True)
                    for j, v in enumerate((emp[k].sum(1), nextc[k].sum(1), emp[k].sum(1) - nextc[k].sum(1), blk[k])):
                        a[j] += list(np.bincount(inv, v.astype(float)) / np.bincount(inv))
    return acc
def ms(v): v = np.array(v); return f"{v.mean():.2f} +- {v.std(ddof=1)/np.sqrt(len(v)):.2f}" if len(v) > 1 else "n/a"
ours = sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300[01]?.bin'))
ours = [f for f in ours if 30009 <= int(f[-9:-4]) <= 30017]
mx = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))
for name, fs in (('ours r4', ours), ('record d8', mx)):
    A = run(fs); print(f"{name}: {len(fs)} files")
    for lab in (2, 3):
        for w in (1, 0):
            a = A.get((lab, w));
            if not a or not a[0]: continue
            print(f"  {X.BUILD_NAMES[lab]} build, {'won' if w else 'lost'}: {len(a[0])} games | empty {ms(a[0])} | next to chain {ms(a[1])} | elsewhere {ms(a[2])} | top-4 2x2 block {ms(a[3])}")
