#!/usr/bin/env python3
"""runs/tbspec.py TRACE G MIN OUTPREFIX [MINTILES [MINBOARDS]]: the frames of real play for src/bin/tb.rs.
A frame = the set of tiles 2^G and above of a board, when they are pairwise distinct (the chain). For each chain seen
in the trace (from `luck --trace`), the placements of the chain on the board are counted up to the 8 symmetries
(canonical = the smallest u64 of the chain-only board). One spec file per chain with MINTILES tiles or more (default
5) and MINBOARDS boards or more (default 1000): OUTPREFIX_<chain>.txt with
  line 1: G | line 2: the chain exponents, largest first | then: COUNT CHAINBOARD(hex), most used first, COUNT >= MIN."""
import sys, collections
import numpy as np
trace, G, MIN, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
MINT = int(sys.argv[5]) if len(sys.argv) > 5 else 5
MINB = int(sys.argv[6]) if len(sys.argv) > 6 else 1000
DUP = len(sys.argv) > 7 and sys.argv[7] == 'dup'      # also the cascade states: exactly one pair of equal tiles of 2^G and above
w = np.fromfile(trace, dtype=np.uint64); w = w[w != 0]
cb = np.zeros(len(w), dtype=np.uint64); ssum = np.zeros(len(w), dtype=np.uint64); sor = np.zeros(len(w), dtype=np.uint64); nbig = np.zeros(len(w), dtype=np.int64)
for i in range(16):
    e = (w >> np.uint64(4 * i)) & np.uint64(15); big = e >= np.uint64(G)
    cb |= np.where(big, e << np.uint64(4 * i), np.uint64(0))
    bit = np.where(big, np.uint64(1) << e, np.uint64(0)); ssum += bit; sor |= bit; nbig += big
ok = ssum == sor                                  # no two equal tiles of 2^G and above
if DUP:
    distinct = np.zeros(len(w), dtype=np.int64)
    for e in range(G, 16): distinct += ((sor >> np.uint64(e)) & np.uint64(1)).astype(np.int64)
    ok = ok | (nbig - distinct == 1)
ucb, cnt = np.unique(cb[ok], return_counts=True)
perms = []
for t in range(8):
    p = [0] * 16
    for r in range(4):
        for c in range(4):
            a, b = r, c
            if t & 1: a, b = b, a
            if t & 2: b = 3 - b
            if t & 4: a = 3 - a
            p[4 * r + c] = 4 * a + b
    perms.append(p)
frames = collections.defaultdict(collections.Counter)
for x, n in zip(ucb.tolist(), cnt.tolist()):
    big = [((x >> (4 * i)) & 15, i) for i in range(16) if (x >> (4 * i)) & 15]
    c = x
    for p in perms[1:]:
        y = 0
        for e, i in big: y |= e << (4 * p[i])
        if y < c: c = y
    frames[tuple(sorted((e for e, _ in big), reverse=True))][c] += n
tot = 0
for key in sorted(frames, key=lambda k: -sum(frames[k].values())):
    nb = sum(frames[key].values())
    if len(key) < MINT or nb < MINB: continue
    items = [(n, c) for c, n in frames[key].items() if n >= MIN]; items.sort(reverse=True)
    kept = sum(n for n, _ in items); name = '_'.join(map(str, key)); states = len(items) * G ** (16 - len(key)); tot += states
    with open('%s_%s.txt' % (out, name), 'w') as f:
        f.write('%d\n%s\n' % (G, ' '.join(map(str, key))))
        for n, c in items: f.write('%d %016x\n' % (n, c))
    print('chain %s: %d boards, %d placements in all, %d kept (count >= %d) holding %.3f%% of the boards, %.3g states' % (name, nb, len(frames[key]), len(items), MIN, 100 * kept / nb, states))
print('total states %.3g' % tot)
