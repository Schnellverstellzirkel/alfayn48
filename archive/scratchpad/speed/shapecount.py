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
sym, A = encode(nib, enc)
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
print(f"{len(b)} boards, encoding {enc} ({A} symbols)")
print("cells | shape | box | in two rows | placements | shared images | reads | distinct contents | table if full | entries for 50% / 90% / 99% of the reads | reads per entry (median entry) | contents read once | 64-byte lines of the full table that are touched")
for n in (4, 5, 6):
    for s in free(n):
        h = max(r for r, c in s) + 1; w = max(c for r, c in s) + 1
        if max(h, w) > 4: continue
        place = {}
        for t in T:
            g = [t(r, c) for r, c in s]; g = norm(g)
            gh = max(r for r, c in g) + 1; gw = max(c for r, c in g) + 1
            for dr in range(4 - gh + 1):
                for dc in range(4 - gw + 1):
                    tup = tuple((r + dr) * 4 + (c + dc) for r, c in g); place.setdefault(frozenset(tup), []).append(tup)
        first = next(iter(place.values())); auts = set()
        for tup in first: auts.add(tuple(first[0].index(x) for x in tup))   # content in the order of tup = content of first[0] permuted
        cnt = np.zeros(A ** n, dtype=np.int64)
        for tups in place.values():
            base = tups[0]; code = None
            for sg in auts:
                c = np.zeros(len(b), dtype=np.int64)
                for j in range(n): c += sym[:, base[sg[j]]] * (A ** j)
                code = c if code is None else np.minimum(code, c)
            cnt += np.bincount(code, minlength=A ** n)
        nz = np.flatnonzero(cnt); c = np.sort(cnt[nz])[::-1]; N = c.sum(); cs = np.cumsum(c)
        cov = [int(np.searchsorted(cs, q * N) + 1) for q in (0.5, 0.9, 0.99)]
        lines = len(np.unique(nz // 16))
        print(f"{n} | {draw(set(s))} | {h}x{w} | {'yes' if min(h, w) <= 2 else 'no'} | {len(place)} | {len(auts)} | {N:,} | {len(nz):,} | {A ** n * 4 / 1e6:.1f} MB | {cov[0]:,} / {cov[1]:,} / {cov[2]:,} | {int(np.median(c))} | {int((c == 1).sum()):,} | {lines:,} ({lines * 64 / 1e6:.1f} MB)")
