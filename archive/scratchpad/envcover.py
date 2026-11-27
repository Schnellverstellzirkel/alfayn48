# coverage of an envelope by fresh games: share of the boards of traced games that lie in the envelope, by tile sum
import sys, numpy as np
env, trace = sys.argv[1], sys.argv[2]
M4 = np.uint64(0xF)
def cells(b): return [(b >> np.uint64(4*i)) & M4 for i in range(16)]
def pack(cs):
    o = np.zeros_like(cs[0])
    for i, c in enumerate(cs): o |= c << np.uint64(4*i)
    return o
def canon(b):
    cs = cells(b); best = None
    for t in range(8):
        perm = []
        for r in range(4):
            for c in range(4):
                a, bb = r, c
                if t & 1: a, bb = bb, a
                if t & 2: bb = 3 - bb
                if t & 4: a = 3 - a
                perm.append(4*a + bb)
        x = pack([cs[perm[i]] for i in range(16)])
        best = x if best is None else np.minimum(best, x)
    return best
def tsum(b):
    s = np.zeros(b.shape, dtype=np.int64)
    for c in cells(b): s += np.where(c > 0, np.int64(1) << c.astype(np.int64), 0)
    return s
raw = np.fromfile(env, dtype=np.uint8); pos = 0; layers = {}
rec = np.dtype([('b', '<u8'), ('m', '<f4')])
first = None
while pos < len(raw):
    i, n = np.frombuffer(raw, dtype='<u4', count=2, offset=pos); pos += 8
    a = np.frombuffer(raw, dtype=rec, count=int(n), offset=pos); pos += 12*int(n)
    if n: layers[int(i)] = np.sort(canon(a['b'].copy()))
    if first is None and n: first = tsum(a['b'][:1])[0] - 2*int(i)
s0 = int(first); print("envelope:", sum(len(v) for v in layers.values()), "states, first tile sum", s0)
t = np.fromfile(trace, dtype=np.uint64); cut = np.nonzero(t == 0)[0]; starts = np.concatenate([[0], cut[:-1] + 1])
tot = {}; hit = {}; entered = []
for s, e in zip(starts, cut):
    g = t[s:e]
    if len(g) == 0: continue
    ts = tsum(g); m = ts >= s0
    if not m.any(): continue
    gb = canon(g[m]); gs = ts[m]; inside = np.zeros(len(gb), dtype=bool)
    for k in range(len(gb)):
        L = layers.get(int((gs[k] - s0)//2))
        if L is not None:
            j = np.searchsorted(L, gb[k]); inside[k] = j < len(L) and L[j] == gb[k]
    for k in range(len(gb)):
        band = int(gs[k] - s0)//32*32 + s0; tot[band] = tot.get(band, 0) + 1; hit[band] = hit.get(band, 0) + int(inside[k])
    entered.append(int(gs[np.argmax(inside)]) if inside.any() else -1)
print("band of tile sum   boards of fresh games   share inside the envelope")
for b in sorted(tot): print("  %6d   %8d   %.3f" % (b, tot[b], hit[b]/tot[b]))
e = np.array(entered); print("games:", len(e), "| never inside:", int((e < 0).sum()), "| median tile sum of first entry:", int(np.median(e[e >= 0])) if (e >= 0).any() else -1)
