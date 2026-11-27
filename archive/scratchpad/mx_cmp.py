# mx_cmp.py: compare full game traces stage by stage (techniques agent B, 2026-11-20).
# Trace format: per game u64 boards b0 x0 b1 x1 ... b_last, then 0; 4 bits per cell, cell i at bits 4i (i = 4*row + col).
# Usage: python3 -I mx_cmp.py NAME=FILE [NAME=FILE ...]
import sys, collections
import numpy as np

SH = (np.arange(16, dtype=np.uint64) * np.uint64(4))
POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64)

def load(path, minrank=14):
    # returns per game: last-board cells, max tile sum; and, for the boards with a tile of minrank or more: cells, gid, pos, last flag, tile sum
    d = np.fromfile(path, dtype='<u8')
    z = np.flatnonzero(d == 0); ng = len(z)
    starts = np.concatenate(([0], z[:-1] + 1)).astype(np.int64)
    lens = z - starts
    gid_all = np.repeat(np.arange(ng, dtype=np.int32), lens + 1)
    pos_all = (np.arange(len(d), dtype=np.int64) - starts[gid_all]).astype(np.int32)
    lastc = ((d[z - 1][:, None] >> SH) & np.uint64(15)).astype(np.uint8)
    maxsum = np.zeros(ng, np.int64)
    keep = np.zeros(len(d), bool); tsa = np.zeros(len(d), np.int32)
    C = 1 << 20
    for a in range(0, len(d), C):
        c = ((d[a:a + C, None] >> SH) & np.uint64(15)).astype(np.uint8)
        t = POW[c].sum(axis=1); tsa[a:a + C] = t
        keep[a:a + C] = (c.max(axis=1) >= minrank) & (d[a:a + C] != 0)
    np.maximum.at(maxsum, gid_all[d != 0], tsa[d != 0])
    lastflag = np.zeros(len(d), bool); lastflag[z - 1] = True
    idx = np.flatnonzero(keep)
    cells = np.empty((len(idx), 16), dtype=np.uint8)
    for a in range(0, len(idx), C):
        cells[a:a + C] = ((d[idx[a:a + C]][:, None] >> SH) & np.uint64(15)).astype(np.uint8)
    out = dict(cells=cells, gid=gid_all[idx], pos=pos_all[idx], last=lastflag[idx], ts=tsa[idx].astype(np.int64), lastc=lastc, maxsum=maxsum, ng=ng, nb=int((d != 0).sum()))
    del d, gid_all, pos_all, tsa, keep
    return out

# the 8 symmetries as cell permutations: new[i] = old[perm[i]]
def perms():
    out = []
    for o in range(8):
        p = []
        for i in range(16):
            r, k = divmod(i, 4)
            if o & 4: r, k = k, r
            if o & 1: k = 3 - k
            if o & 2: r = 3 - r
            p.append(r * 4 + k)
        out.append(p)
    return np.array(out)
PERMS = perms()

def canon(cells):
    # orientation: largest tile at cell 0 if it sits in a corner; then the larger of cells 1 and 4 at cell 1
    n = len(cells); best = cells.copy()
    key = np.full(n, -1, dtype=np.int64)
    for p in PERMS:
        t = cells[:, p]
        k = (t[:, 0].astype(np.int64) << 8) + (t[:, 1].astype(np.int64) << 4) + t[:, 2]
        upd = k > key
        best[upd] = t[upd]; key[upd] = k[upd]
    return best

def alive(cells):
    c = cells.reshape(-1, 4, 4)
    a = (c == 0).any(axis=(1, 2))
    a |= ((c[:, :, 1:] == c[:, :, :-1]) & (c[:, :, 1:] > 0)).any(axis=(1, 2))
    a |= ((c[:, 1:, :] == c[:, :-1, :]) & (c[:, 1:, :] > 0)).any(axis=(1, 2))
    return a

def tsum(cells):
    out = np.empty(len(cells), dtype=np.int64)
    for a in range(0, len(cells), 1 << 20):
        out[a:a + (1 << 20)] = POW[cells[a:a + (1 << 20)]].sum(axis=1)
    return out

def popcount(x):
    x = x.copy(); n = np.zeros(len(x), dtype=np.int64)
    while x.any():
        n += x & 1; x >>= 1
    return n

def layout_of(cc, ranks):
    # cells of the given ranks (first occurrence), -1 when absent; cc canonical cells (n,16)
    out = np.full((len(cc), len(ranks)), -1, dtype=np.int8)
    for j, r in enumerate(ranks):
        m = cc == r
        has = m.any(axis=1)
        out[has, j] = np.argmax(m[has], axis=1)
    return out

def topk_cells(cc, k):
    # canonical cells of the k largest tiles (largest first, ties by cell index)
    key = cc.astype(np.int32) * 16 + (15 - np.arange(16))
    return np.argsort(-key, axis=1, kind='stable')[:, :k]

def cls_set(tk):
    s = np.sort(tk, axis=1); k = tk.shape[1]
    if k == 4:
        row = (s == np.array([0, 1, 2, 3])).all(axis=1); blk = (s == np.array([0, 1, 4, 5])).all(axis=1)
        return np.where(row, 'row', np.where(blk, 'block', 'other'))
    if k == 8:
        two = (s == np.arange(8)).all(axis=1); blk = (s == np.array([0, 1, 2, 4, 5, 6, 8, 9])).all(axis=1)
        b24 = (s == np.array([0, 1, 4, 5, 8, 9, 12, 13])).all(axis=1)
        return np.where(two, 'two rows', np.where(b24, '2x4 cols', np.where(blk, '3+3+2', 'other')))
    return np.array(['?'] * len(tk))

def fmt_tab(cnt, tot, k=8):
    return ', '.join(f"{key} {100*v/tot:.1f}%" for key, v in cnt.most_common(k))

BANDS = [0, 16384, 24576, 28672, 29696, 30720, 31744, 32256, 32512, 32640, 32768]

def analyse(name, path):
    L = load(path)
    cells, gid, pos, last, ts, lastc, maxsum, ng = L['cells'], L['gid'], L['pos'], L['last'], L['ts'], L['lastc'], L['maxsum'], L['ng']
    mx = cells.max(axis=1)
    won = lastc.max(axis=1) >= 15
    dead = ~alive(lastc)
    lastsum = tsum(lastc)
    reach14 = np.zeros(ng, bool); reach14[np.unique(gid)] = True
    class _D: pass
    d = range(L['nb'])
    print(f"===== {name}: {ng} games, {len(d)} boards; 32768 in {won.sum()} ({100*won.mean():.1f}% +- {100*np.sqrt(won.mean()*(1-won.mean())/ng):.1f}); dead {dead.sum()}; other ends {(~won & ~dead).sum()}")
    print(f"  games with a 16384: {reach14.sum()}; of these won {won[reach14].sum()} ({100*won[reach14].mean():.1f}%)")
    # death per band: hazard (deaths in band / games that entered the band) and share of games with a 16384
    print("  band of tile sum | entered | died | hazard % | deaths as % of games with 16384")
    n14 = reach14.sum()
    for lo, hi in zip(BANDS[:-1], BANDS[1:]):
        ent = (maxsum >= lo).sum()
        die = (dead & (lastsum >= lo) & (lastsum < hi)).sum()
        die14 = (dead & reach14 & (lastsum >= lo) & (lastsum < hi)).sum()
        h = die / max(ent, 1)
        print(f"  {lo:>6}-{hi-1:<6} | {ent:>5} | {die:>4} | {100*h:5.2f} +- {100*np.sqrt(h*(1-h)/max(ent,1)):.2f} | {100*die14/max(n14,1):5.2f}")
    after = dead & (lastsum >= 32768)
    print(f"  dead with tile sum >= 32768 and no 32768: {after.sum()} ({100*after.sum()/max(n14,1):.2f}% of games with 16384)")

    # boards to move (even positions, not the last board) in the stage of the 16384 (max rank 14)
    isb = (pos % 2 == 0) & ~last
    st = isb & (mx == 14)
    gw = won[gid]; gd = dead[gid]
    cc = canon(cells[st]); tss = ts[st]; gws = gw[st]; gds = gd[st]
    emp = (cells[st] == 0).sum(axis=1)
    ntile = 16 - emp
    exc = ntile - popcount(tss)
    lay4 = topk_cells(cc, 4)
    def cls4(l):
        s = np.sort(l, axis=1)
        row = (s == np.array([0, 1, 2, 3])).all(axis=1)
        blk = (s == np.array([0, 1, 4, 5])).all(axis=1)
        return np.where(row, 'row', np.where(blk, 'block', 'other'))
    c4 = cls_set(lay4)
    c8 = cls_set(topk_cells(cc, 8))
    print("  boards to move with a 16384, by band: mean empty cells | mean excess tiles (count - popcount(sum)) | top-4 class")
    for lo, hi in zip(BANDS[1:-1], BANDS[2:]):
        m = (tss >= lo) & (tss < hi)
        if not m.any(): continue
        cnt = collections.Counter(c4[m])
        print(f"  {lo:>6}-{hi-1:<6} n {m.sum():>8} | empty {emp[m].mean():.2f} (won {emp[m & gws].mean():.2f}, lost {emp[m & gds].mean() if (m&gds).any() else float('nan'):.2f}) | excess {exc[m].mean():.2f} | top4 {fmt_tab(cnt, m.sum(), 3)} | top8 {fmt_tab(collections.Counter(c8[m]), m.sum(), 3)}")

    # carry events: move t whose afterstate holds more tiles of rank r than the board before (r = top merge of the move)
    bi = np.flatnonzero(isb)
    xi = bi + 1
    cb, cx = cells[bi], cells[xi]
    created = np.zeros(len(bi), dtype=np.int8)
    for r in range(2, 16):
        inc = (cx == r).sum(axis=1) > (cb == r).sum(axis=1)
        created[inc] = r
    m14 = mx[bi] == 14
    print("  carries in the stage of the 16384 (afterstate of the move that makes the tile):")
    for r in (13, 12, 11, 10, 9, 8, 7):
        sx = ts[xi]
        sel = m14 & (created == r) & (sx >= 32768 - (1 << r)) & (sx < 32768 - (1 << (r - 1)))
        if not sel.any(): continue
        xs = cx[sel]; c = canon(xs); s = tsum(xs); e = (xs == 0).sum(axis=1); ex = (16 - e) - popcount(s)
        w = gw[xi[sel]]
        ranks = list(range(14, max(r, 14 - 7) - 1, -1))
        top = [14, 13, 12, 11]
        k4 = cls_set(topk_cells(c, 4)); k8 = cls_set(topk_cells(c, 8))
        print(f"   make {1<<r:>5} at sum {32768-(1<<r)}: n {sel.sum():>5} (won {w.mean()*100:.1f}%) | empty {e.mean():.2f} (won {e[w].mean():.2f}, lost {e[~w].mean() if (~w).any() else float('nan'):.2f}) | excess {ex.mean():.2f} (won {ex[w].mean():.2f}, lost {ex[~w].mean() if (~w).any() else float('nan'):.2f}) | top4 {fmt_tab(collections.Counter(k4), len(k4), 3)} | top8 {fmt_tab(collections.Counter(k8), len(k8), 4)}")
        lay6 = topk_cells(c, 6)
        cnt = collections.Counter(tuple(int(v) for v in row) for row in lay6)
        print(f"     cells of the 6 largest (canonical): {fmt_tab(cnt, len(lay6), 5)}")
    # breaks: the 4 largest form a row (or a 2x2 corner block) before the move and not after, their values unchanged
    bm, xm = cb[m14], cx[m14]
    bc = canon(bm); xc = canon(xm)
    lb = cls_set(topk_cells(bc, 4)); lx = cls_set(topk_cells(xc, 4))
    same = (np.sort(bm, axis=1)[:, -4:] == np.sort(xm, axis=1)[:, -4:]).all(axis=1)
    wm = gw[xi[m14]]; sm = ts[bi[m14]]
    for k in ('row', 'block'):
        for lo, hi in ((16384, 29696), (29696, 32768)):
            bb = (sm >= lo) & (sm < hi)
            a_ = (lb == k) & same & bb
            br = a_ & (lx != k)
            print(f"  sum {lo}-{hi-1}: moves with the 4 largest as a {k}: {a_.sum()}, moves that break it: {br.sum()} ({1000*br.sum()/max(a_.sum(),1):.2f} per 1000; won games {1000*(br&wm).sum()/max((a_&wm).sum(),1):.2f}, lost {1000*(br&~wm).sum()/max((a_&~wm).sum(),1):.2f})")
    p14 = np.argmax(bm == 14, axis=1)
    kind = np.where(np.isin(p14, [0, 3, 12, 15]), 'corner', np.where(np.isin(p14, [5, 6, 9, 10]), 'inner', 'edge'))
    print(f"  where the 16384 sits on the boards to move of its stage: {fmt_tab(collections.Counter(kind), len(kind), 3)}")
    return dict(cells=cells, gid=gid, pos=pos, won=won, dead=dead)

if __name__ == '__main__':
    for a in sys.argv[1:]:
        n, p = a.split('=', 1)
        analyse(n, p)
