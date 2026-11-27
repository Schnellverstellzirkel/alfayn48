# shapecount.py DUMP [--enc NAME]: on the late boards of DUMP (u64 each), for every connected shape of 4, 5 and 6 cells that fits
# the board: how many distinct contents occur over all its placements (one table per shape, shared entries folded), and
# how concentrated they are. Speed agent, 2026-11-18 (cycle 15).
import sys, itertools, numpy as np
dump = sys.argv[1]; enc = sys.argv[sys.argv.index('--enc') + 1] if '--enc' in sys.argv else 'exact'
b = np.fromfile(dump, dtype=np.uint64)
nib = np.stack([(b >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], axis=1).astype(np.int64)   # cell i = row i // 4, column i % 4
mx = nib.max(axis=1, keepdims=True)
def encode(nib, enc):
    if enc == 'exact': return nib, 16
    if enc == 'rel':    # tiles of 128 and more: by their distance to the largest tile (0 = the largest); smaller: exact. 7 + 8 symbols
        return np.where(nib >= 7, 7 + np.minimum(mx - nib, 7), nib), 15
    if enc.startswith('rank'):   # rankL_R: tiles >= 2^L by their rank among the distinct large values of the board (1 = largest), capped at R; smaller exact
        L, R = [int(x) for x in enc[4:].split('_')]
        big = np.where(nib >= L, nib, 0); srt = -np.sort(-big, axis=1)   # descending
        # rank of value v = number of distinct large values >= v
        dist = np.concatenate([np.ones((len(nib), 1), dtype=bool), srt[:, 1:] != srt[:, :-1]], axis=1) & (srt > 0)
        rank = np.zeros_like(nib)
        for j in range(16):   # for each cell: count distinct large values >= its value
            v = nib[:, j:j + 1]; rank[:, j] = (dist & (srt >= v)).sum(axis=1)
        return np.where(nib >= L, L - 1 + np.minimum(rank, R), nib), L + R
    raise SystemExit('unknown encoding')
encs = sys.argv[sys.argv.index('--encs') + 1].split(',')
E = {e: encode(nib, e) for e in encs}
def norm(cells): r0 = min(r for r, c in cells); c0 = min(c for r, c in cells); return tuple((r - r0, c - c0) for r, c in cells)
T = [lambda r, c: (r, c), lambda r, c: (c, -r), lambda r, c: (-r, -c), lambda r, c: (-c, r), lambda r, c: (r, -c), lambda r, c: (-r, c), lambda r, c: (c, r), lambda r, c: (-c, -r)]
def free(n):
    shapes = {((0, 0),)}
    for _ in range(n - 1):
        nxt = set()
        for s in shapes:
            for (r, c) in s:
                for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    p = (r + dr, c + dc)
                    if p not in s: nxt.add(tuple(sorted(norm(s + (p,)))))
        shapes = nxt
    out = set()
    for s in shapes: out.add(min(tuple(sorted(norm([t(r, c) for r, c in s]))) for t in T))
    return sorted(out)
def draw(s):
    h = max(r for r, c in s) + 1; w = max(c for r, c in s) + 1
    return '/'.join(''.join('#' if (r, c) in s else '.' for c in range(w)) for r in range(h))
print(f"{len(b)} boards; per shape and encoding: symbols | table if full | distinct contents | entries for 99% of the reads | exact contents per entry | reads that are the main exact content of their entry")
only = set(sys.argv[sys.argv.index('--shapes') + 1].split(',')) if '--shapes' in sys.argv else None
for n in (5, 6):
    for s in free(n):
        h = max(r for r, c in s) + 1; w = max(c for r, c in s) + 1
        if max(h, w) > 4 or (only is None and min(h, w) > 2) or (only is not None and draw(set(s)) not in only): continue
        place = {}
        for t in T:
            g = norm([t(r, c) for r, c in s]); gh = max(r for r, c in g) + 1; gw = max(c for r, c in g) + 1
            for dr in range(4 - gh + 1):
                for dc in range(4 - gw + 1):
                    tup = tuple((r + dr) * 4 + (c + dc) for r, c in g); place.setdefault(frozenset(tup), []).append(tup)
        first = next(iter(place.values())); auts = set(tuple(first[0].index(x) for x in tup) for tup in first)
        def codes(sym, A):
            out = []
            for tups in place.values():
                base = tups[0]; code = None
                for sg in auts:
                    c = np.zeros(len(b), dtype=np.int64)
                    for j in range(n): c += sym[:, base[sg[j]]] * (A ** j)
                    code = c if code is None else np.minimum(code, c)
                out.append(code)
            return np.concatenate(out)
        ex = codes(nib, 16); N = len(ex); dex = len(np.unique(ex))
        print(f"{n} | {draw(set(s))} | {len(place)} placements | exact: 16 symbols | {16 ** n * 4 / 1e6:.1f} MB | {dex:,} distinct")
        for e in encs:
            sym, A = E[e]; ec = codes(sym, A); u, cnt = np.unique(ec, return_counts=True); c = np.sort(cnt)[::-1]; cov = int(np.searchsorted(np.cumsum(c), 0.99 * N) + 1)
            pk, pc = np.unique(ec * (1 << 24) + ex, return_counts=True); grp = pk >> 24; starts = np.flatnonzero(np.concatenate([[True], grp[1:] != grp[:-1]]))
            pure = np.maximum.reduceat(pc, starts).sum() / N
            print(f"    {e} | {A} | {A ** n * 4 / 1e6:.1f} MB | {len(u):,} | {cov:,} | {len(pk) / len(u):.2f} | {100 * pure:.1f}%")
