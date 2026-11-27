# mx_cmp2.py: compare full game traces build step by build step (techniques agent B, 2026-11-20).
# Trace format: per game u64 boards b0 x0 b1 x1 ... b_last, then 0; 4 bits per cell, cell i at bits 4i (i = 4*row + col).
# Works on chunks of games, so memory stays under 1 GB. Usage: python3 mx_cmp2.py NAME=FILE [NAME=FILE ...]
import sys, collections
import numpy as np

SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64)
ENTRY = {r: 32768 - (1 << r) for r in range(7, 14)}       # tile sum when rank r is made in the stage of the 16384
BUILD_NAMES = ['8192', '4096', '2048', '1024', '512', '256', '128', 'cascade']
BANDS = [16384, 24576, 28672, 29696, 30720, 31744, 32256, 32512, 32640, 32768, 1 << 20]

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
NB = [[j for j in (i - 4, i + 4, i - 1 if i % 4 else -1, i + 1 if i % 4 < 3 else -1) if 0 <= j < 16] for i in range(16)]
ADJ = np.zeros((16, 16), bool)
for i in range(16):
    for j in NB[i]: ADJ[i, j] = True
MAN = np.array([[abs(i // 4 - j // 4) + abs(i % 4 - j % 4) for j in range(16)] for i in range(16)])

def canon(cells):
    n = len(cells); best = cells.copy(); key = np.full(n, -1, dtype=np.int64)
    for p in PERMS:
        t = cells[:, p]
        k = (t[:, 0].astype(np.int64) << 8) + (t[:, 1].astype(np.int64) << 4) + t[:, 2]
        u = k > key; best[u] = t[u]; key[u] = k[u]
    return best

def alive(c):
    c = c.reshape(-1, 4, 4)
    a = (c == 0).any(axis=(1, 2))
    a |= ((c[:, :, 1:] == c[:, :, :-1]) & (c[:, :, 1:] > 0)).any(axis=(1, 2))
    a |= ((c[:, 1:, :] == c[:, :-1, :]) & (c[:, 1:, :] > 0)).any(axis=(1, 2))
    return a

def popcount(x):
    x = x.copy(); n = np.zeros(len(x), dtype=np.int64)
    while x.any(): n += x & 1; x >>= 1
    return n

def topk(cc, k):
    key = cc.astype(np.int32) * 16 + (15 - np.arange(16))
    return np.argsort(-key, axis=1, kind='stable')[:, :k]

CL4 = {(0, 1, 2, 3): 1, (0, 1, 4, 5): 2}        # 0 other, 1 row, 2 block
CL8 = {tuple(range(8)): 1, (0, 1, 2, 4, 5, 6, 8, 9): 2, (0, 1, 4, 5, 8, 9, 12, 13): 3}
N4 = ['other', 'row', 'block']; N8 = ['other', 'two rows', '3+3+2', '2x4 cols']
def cls(tk, table):
    s = np.sort(tk, axis=1); out = np.zeros(len(tk), np.int8)
    for pat, v in table.items(): out[(s == np.array(pat)).all(axis=1)] = v
    return out

def slide_row(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))

def slide_board(c, d):
    # d: 0 left, 1 right, 2 up, 3 down; c: list of 16 exponents, cell = 4*row + col
    n = [0] * 16
    for r in range(4):
        idx = [r * 4 + k for k in range(4)] if d < 2 else [k * 4 + r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide_row([c[i] for i in idx])): n[i] = v
    return n

def chunks(path, games_per_chunk=100):
    d = np.fromfile(path, dtype='<u8'); z = np.flatnonzero(d == 0)
    for a in range(0, len(z), games_per_chunk):
        lo = 0 if a == 0 else z[a - 1] + 1; hi = z[min(a + games_per_chunk, len(z)) - 1] + 1
        yield d[lo:hi]

def features(d, g0):
    z = np.flatnonzero(d == 0); ng = len(z)
    starts = np.r_[0, z[:-1] + 1]; lens = z - starts
    gid = np.repeat(np.arange(ng), lens + 1); pos = np.arange(len(d)) - starts[gid]
    cells = ((d[:, None] >> SH) & np.uint64(15)).astype(np.uint8)
    ts = POW[cells].sum(axis=1); mx = cells.max(axis=1)
    lastc = cells[z - 1]; won = lastc.max(axis=1) >= 15; dead = ~alive(lastc); lastsum = ts[z - 1]
    maxsum = np.zeros(ng, np.int64); nz = d != 0; np.maximum.at(maxsum, gid[nz], ts[nz])
    reach14 = np.zeros(ng, bool); reach14[gid[nz & (mx >= 14)]] = True
    G = dict(won=won, dead=dead, lastsum=lastsum, maxsum=maxsum, reach14=reach14, lastc=lastc)
    # moves in the stage of the 16384: b at even pos, x = next element
    isb = nz & (pos % 2 == 0) & (pos < lens[gid] - 1) & (mx == 14)
    bi = np.flatnonzero(isb); xi = bi + 1
    cb, cx = cells[bi], cells[xi]
    created = np.zeros(len(bi), np.int8)
    for r in range(2, 16):
        created[(cx == r).sum(axis=1) > (cb == r).sum(axis=1)] = r
    tsx = ts[xi]
    entry = np.zeros(len(bi), np.int8)
    for r, e in ENTRY.items():
        entry[(created == r) & (tsx >= e) & (tsx < 32768 - (1 << (r - 1)))] = r
    # build step label of each move: number of entries made before this move in its game
    eg = gid[bi]
    isent = entry > 0
    cum = np.cumsum(isent) - isent        # entries before this move (global), then subtract per game start
    first = np.r_[True, eg[1:] != eg[:-1]]
    base = np.maximum.accumulate(np.where(first, cum, 0))
    label = np.minimum(cum - base, 7)
    # per move features
    emp = (cb == 0).sum(axis=1)
    exc = (16 - emp) - popcount(ts[bi])
    cc = canon(cb)
    c4 = cls(topk(cc, 4), CL4); c8 = cls(topk(cc, 8), CL8)
    xc = canon(cx); x4 = cls(topk(xc, 4), CL4)
    same4 = (np.sort(cb, axis=1)[:, -4:] == np.sort(cx, axis=1)[:, -4:]).all(axis=1)
    band = np.searchsorted(BANDS, ts[bi], side='right') - 1
    p14 = np.argmax(cb == 14, axis=1)
    M = dict(g=eg + g0, label=label.astype(np.int8), emp=emp.astype(np.int8), exc=exc.astype(np.int8), c4=c4, c8=c8, x4=x4,
             same4=same4, band=band.astype(np.int8), corner=np.isin(p14, [0, 3, 12, 15]), won=won[eg])
    # breaks: forced (no legal move keeps the top-4 shape) or chosen
    brk = np.zeros(len(bi), np.int8)
    for i in np.flatnonzero(((c4 == 1) | (c4 == 2)) & same4 & (x4 != c4)):
        c = cb[i].tolist(); top = sorted(c)[-4:]; keep = False
        for dmove in range(4):
            n = slide_board(c, dmove)
            if n == c or sorted(n)[-4:] != top: continue
            if cls(topk(canon(np.array([n], np.uint8)), 4), CL4)[0] == c4[i]: keep = True; break
        brk[i] = 1 if keep else 2
    M['brk'] = brk
    # the builder: the largest tile below the tail (tail = the tile of rank 14 - label); its distance to the tail
    tr = (14 - np.minimum(label, 6)).astype(np.int64)
    hast = (cb == tr[:, None]).any(axis=1)
    tcell = np.argmax(cb == tr[:, None], axis=1)
    low = np.where(cb < tr[:, None], cb, 0)
    brank = low.max(axis=1); bcell = np.argmax(low == brank[:, None], axis=1)
    M['bdist'] = np.where(hast & (label < 7), MAN[bcell, tcell], -1).astype(np.int8)
    M['bgap'] = (tr - 1 - brank).astype(np.int8)          # 0: the builder already has the target rank minus nothing
    # entry events: the new tile of rank r against the tail (the tile of rank r+1) on the afterstate
    k = np.flatnonzero(isent)
    E = dict(g=eg[k] + g0, r=entry[k], t=pos[bi[k]] // 2, won=won[eg[k]], label=label[k])
    xs = cx[k]; rr = entry[k].astype(np.int64)
    newc = [np.flatnonzero(xs[i] == rr[i]) for i in range(len(k))]
    tailc = [np.flatnonzero(xs[i] == rr[i] + 1) for i in range(len(k))]
    adj = np.array([bool(ADJ[np.ix_(newc[i], tailc[i])].any()) if len(newc[i]) and len(tailc[i]) else False for i in range(len(k))])
    man = np.array([int(MAN[np.ix_(newc[i], tailc[i])].min()) if len(newc[i]) and len(tailc[i]) else -1 for i in range(len(k))])
    exs = (16 - (xs == 0).sum(axis=1)) - popcount(tsx[k])
    xcc = canon(xs)
    lay = topk(xcc, 6)
    E.update(adj=adj, man=man, emp=(xs == 0).sum(axis=1).astype(np.int8), exc=exs.astype(np.int8),
             c4=cls(topk(xcc, 4), CL4), c8=cls(topk(xcc, 8), CL8), lay=[tuple(int(v) for v in row) for row in lay],
             newcell=[int(xcc[i].tolist().index(rr[i])) if rr[i] in xcc[i] else -1 for i in range(len(k))])
    # the tail and the new tile on the canonical board
    E['pair'] = []
    for i in range(len(k)):
        row = xcc[i].tolist(); r_ = int(rr[i])
        E['pair'].append((row.index(r_ + 1) if (r_ + 1) in row else -1, row.index(r_) if r_ in row else -1))
    last_label = np.full(ng, -1, np.int8)
    if len(bi): last_label[eg] = label          # label of the last move of each game (assignment keeps the last)
    G['label'] = last_label
    # all boards to move from tile sum 4096: the largest tile off a corner, by tile sum bin of 1024 (for agent D)
    ab = nz & (pos % 2 == 0) & (ts >= 4096) & (ts < 33792)
    pm = np.argmax(cells[ab] == mx[ab][:, None], axis=1)
    off = ~np.isin(pm, [0, 3, 12, 15])
    bins = (ts[ab] // 1024).astype(np.int64)
    G['offc'] = np.bincount(bins, weights=off, minlength=33)[:33]; G['offn'] = np.bincount(bins, minlength=33)[:33]
    return G, M, E

def cat(parts):
    out = {}
    for k in parts[0]:
        v = [p[k] for p in parts]
        if k in ('offc', 'offn'): out[k] = sum(v); continue
        out[k] = sum(v, []) if isinstance(v[0], list) else np.concatenate(v)
    return out

def pct(x): return 100 * np.mean(x) if len(x) else float('nan')
def se(p, n): return 100 * np.sqrt(p * (1 - p) / max(n, 1))

def report(name, path):
    Gs, Ms, Es = [], [], []; g0 = 0
    for d in chunks(path):
        G, M, E = features(d, g0); g0 += len(G['won']); Gs.append(G); Ms.append(M); Es.append(E)
    G, M, E = cat(Gs), cat(Ms), cat(Es)
    ng = len(G['won']); won, dead, r14 = G['won'], G['dead'], G['reach14']; n14 = r14.sum()
    print(f"===== {name}: {ng} games; 32768 in {won.sum()} ({pct(won):.1f}% +- {se(won.mean(), ng):.1f}); dead {dead.sum()}; games with a 16384 {n14}, of these won {pct(won[r14]):.1f}%")
    print("  death per band of tile sum of the last board: entered | died | hazard % | deaths as % of games with 16384")
    for lo, hi in zip(BANDS[:-1], BANDS[1:]):
        ent = (G['maxsum'] >= lo).sum(); die = (dead & r14 & (G['lastsum'] >= lo) & (G['lastsum'] < hi)).sum()
        print(f"    {lo:>6}-{min(hi, 99999) - 1:<6} | {ent:>5} | {die:>4} | {100 * die / max(ent, 1):5.2f} +- {se(die / max(ent, 1), ent):.2f} | {100 * die / n14:5.2f}")
    print("  build steps (from the entry carry of the tile above to the entry carry of this tile; 'cascade' = after the 128 at 32640):")
    print("    build | entered | died | hazard % | % of 16384 games | moves mean (median) | empty mean | excess mean | top4 row/block | top8 two rows/3+3+2")
    lab = G['label']
    for b in range(8):
        ent = (r14 & (lab >= b)).sum(); die = (r14 & dead & (lab == b)).sum()
        m = M['label'] == b
        # moves per build: count of moves with this label in games that left the build (made the tile)
        gl = M['g'][m]; done = lab[gl] > b
        cnt = np.bincount(gl[done], minlength=ng)[np.flatnonzero(lab > b)] if b < 7 else np.array([])
        mv = f"{cnt.mean():6.0f} ({np.median(cnt):5.0f})" if len(cnt) else "   -  "
        print(f"    {BUILD_NAMES[b]:>7} | {ent:>5} | {die:>4} | {100 * die / max(ent, 1):5.2f} +- {se(die / max(ent, 1), ent):.2f} | {100 * die / n14:5.2f} | {mv} | "
              f"{M['emp'][m].mean():.2f} (won {M['emp'][m & M['won']].mean():.2f}, lost {M['emp'][m & ~M['won']].mean():.2f}) | {M['exc'][m].mean():.2f} | "
              f"{pct(M['c4'][m] == 1):.0f}/{pct(M['c4'][m] == 2):.0f} | {pct(M['c8'][m] == 1):.0f}/{pct(M['c8'][m] == 2):.0f}")
    print("  share of moves with 0 or 1 empty cell, by build step: " + ', '.join(f"{BUILD_NAMES[b]} {pct(M['emp'][M['label'] == b] <= 1):.1f}%" for b in range(8)))
    print("  the builder (largest tile below the tail) during each build: distance to the tail, mean (won / lost games); share next to the tail; by the builder's rank below the target")
    for b in range(7):
        m = (M['label'] == b) & (M['bdist'] >= 0)
        if not m.any(): continue
        bd = M['bdist'][m]; w = M['won'][m]; gp = M['bgap'][m]
        per = ', '.join(f"gap {k}: {bd[gp == k].mean():.2f} ({pct(bd[gp == k] == 1):.0f}% adj)" for k in range(0, 4) if (gp == k).any())
        print(f"    build {BUILD_NAMES[b]:>5}: distance {bd.mean():.2f} (won {bd[w].mean():.2f}, lost {bd[~w].mean():.2f}) | next to the tail {pct(bd == 1):.1f}% | {per}")
    print("  entry carries: where the new tile is made against the tail (tile of the rank above)")
    for r in range(13, 6, -1):
        m = E['r'] == r
        if not m.any(): continue
        w = E['won'][m]
        adj = E['adj'][m]; man = E['man'][m]
        print(f"    make {1 << r:>5}: n {m.sum():>4} | next to the tail {pct(adj):.1f}% (won games {pct(adj[w]):.1f}, lost {pct(adj[~w]):.1f}) | distance mean {man[man >= 0].mean():.2f} | "
              f"empty {E['emp'][m].mean():.2f} | excess {E['exc'][m].mean():.2f} | top4 {N4[0]} {pct(E['c4'][m] == 0):.0f}% row {pct(E['c4'][m] == 1):.0f}% block {pct(E['c4'][m] == 2):.0f}%")
        pairs = collections.Counter(p for p, mm in zip(E['pair'], m) if mm)
        print(f"        (tail cell, new cell) canonical: " + ', '.join(f"{k} {100 * v / m.sum():.0f}%" for k, v in pairs.most_common(6)))
        lays = collections.Counter(l for l, mm in zip(E['lay'], m) if mm)
        print(f"        cells of the 6 largest: " + ', '.join(f"{k} {100 * v / m.sum():.0f}%" for k, v in lays.most_common(4)))
    print("  breaks of the top-4 shape (values unchanged), per 1000 moves that hold it, by build step:")
    for k, nm in ((1, 'row'), (2, 'block')):
        s = []
        for b in range(8):
            a = (M['label'] == b) & (M['c4'] == k) & M['same4']; br = a & (M['x4'] != k)
            ch = br & (M['brk'] == 1)
            s.append(f"{BUILD_NAMES[b]} {1000 * br.sum() / max(a.sum(), 1):.2f} (chosen {1000 * ch.sum() / max(a.sum(), 1):.2f}, n {a.sum()})")
        print(f"    {nm}: " + ', '.join(s))
    print("  largest tile off a corner, share of boards to move by tile sum (bins of 1024): " + ', '.join(f"{1024*b}: {100*G['offc'][b]/G['offn'][b]:.0f}%" for b in range(4, 33) if G['offn'][b]))
    print(f"  16384 in a corner on {pct(M['corner']):.1f}% of the moves of its stage; by build: " + ', '.join(f"{BUILD_NAMES[b]} {pct(M['corner'][M['label'] == b]):.0f}%" for b in range(8)))

if __name__ == '__main__':
    for a in sys.argv[1:]:
        n, p = a.split('=', 1); report(n, p)
