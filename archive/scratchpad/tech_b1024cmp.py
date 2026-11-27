# techniques agent A: how the 1024 build is played, ours against the record player's d4. Boards of build label 3 (after the 8192,
# 4096 and 2048 entries in the stage of the 16384, the same label as mx_cmp2.py), in bands of loose sum (tile sum - 30720).
# Usage: python3 tech_b1024cmp.py NAME=FILE[,FILE...] ...
import sys, numpy as np, collections
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mx_cmp2.py').read()
exec(src.split("def features")[0])
LB = [0, 128, 384, 640, 1024, 1 << 20]; BN = ['0-127', '128-383', '384-639', '640-1023', '1024+']
NBA = np.full((16, 4), 16); 
for i in range(16): NBA[i, :len(NB[i])] = NB[i]
def feats(d):
    z = np.flatnonzero(d == 0); ng = len(z); starts = np.r_[0, z[:-1] + 1]; lens = z - starts
    gid = np.repeat(np.arange(ng), lens + 1); pos = np.arange(len(d)) - starts[gid]
    cells = ((d[:, None] >> SH) & np.uint64(15)).astype(np.uint8); ts = POW[cells].sum(axis=1); mx = cells.max(axis=1); nz = d != 0
    lastc = cells[z - 1]; won = lastc.max(axis=1) >= 15
    isb = nz & (pos % 2 == 0) & (pos < lens[gid] - 1) & (mx == 14); bi = np.flatnonzero(isb); xi = bi + 1
    cb, cx = cells[bi], cells[xi]; created = np.zeros(len(bi), np.int8)
    for r in range(2, 16): created[(cx == r).sum(axis=1) > (cb == r).sum(axis=1)] = r
    tsx = ts[xi]; entry = np.zeros(len(bi), np.int8)
    for r, e in ENTRY.items(): entry[(created == r) & (tsx >= e) & (tsx < 32768 - (1 << (r - 1)))] = r
    eg = gid[bi]; isent = entry > 0; cum = np.cumsum(isent) - isent; first = np.r_[True, eg[1:] != eg[:-1]]
    base = np.maximum.accumulate(np.where(first, cum, 0)); label = np.minimum(cum - base, 7)
    k = label == 3; cb = cb[k]; eg = eg[k]; loose = ts[bi][k] - 30720
    # the step died: the game's last label-3 board is its last board and the game was lost
    lastb = np.r_[eg[1:] != eg[:-1], True]
    died = np.zeros(len(eg), bool); gl = eg[lastb]; endpos = (bi[k][lastb] >= z[gl] - 3)
    stepdied = np.zeros(ng, bool); stepdied[gl[endpos & ~won[gl]]] = True
    cc = canon(cb); n = len(cc); R = np.arange(n)
    ok = ((cc == 14).sum(1) == 1) & ((cc == 13).sum(1) == 1) & ((cc == 12).sum(1) == 1) & ((cc == 11).sum(1) == 1)
    p13 = np.argmax(cc == 13, 1); p12 = np.argmax(cc == 12, 1); p11 = np.argmax(cc == 11, 1)
    shape = p13 * 256 + p12 * 16 + p11
    emp = (cc == 0).sum(1); lo = np.where(cc < 11, cc, 0); nlo = (lo > 0).sum(1)
    lm = lo.max(1); plm = np.argmax(lo == lm[:, None], 1)
    dist = MAN[p11, plm]
    # snake from the tail: next = neighbour with the largest loose rank below the current one
    pad = np.concatenate([lo, np.zeros((n, 1), np.uint8)], 1)
    cur = p11.copy(); curv = np.full(n, 11); slen = np.zeros(n, int); ssum = np.zeros(n, np.int64); alive_ = np.ones(n, bool)
    for _ in range(10):
        nb = NBA[cur]; v = pad[R[:, None], nb].astype(int); v[v >= curv[:, None]] = 0
        j = v.argmax(1); bv = v[R, j]; go = alive_ & (bv > 0)
        slen += go; ssum += np.where(go, 1 << bv, 0); cur = np.where(go, nb[R, j], cur); curv = np.where(go, bv, curv); alive_ = go
    # snake from the builder (the largest loose tile): length, share of the loose sum, and whether its end can be fed
    cur = plm.copy(); curv = lm.astype(int); blen = np.zeros(n, int); bsum = (1 << curv).astype(np.int64); al = np.ones(n, bool)
    for _ in range(10):
        nb = NBA[cur]; v = pad[R[:, None], nb].astype(int); v[v >= curv[:, None]] = 0
        j = v.argmax(1); bv = v[R, j]; go = al & (bv > 0)
        blen += go; bsum += np.where(go, 1 << bv, 0); cur = np.where(go, nb[R, j], cur); curv = np.where(go, bv, curv); al = go
    padc = np.concatenate([cc, np.full((n, 1), 99, np.uint8)], 1); nbe = padc[R[:, None], NBA[cur]].astype(int)
    fed = ((nbe == 0) | (nbe == curv[:, None])).any(1)
    dup = np.zeros(n, int)
    for r in range(6, 11): dup += (lo == r).sum(1) >= 2
    # the cell row of the tail: in the row of the 16384 (row 0) or not
    adj = ADJ[p11, plm]
    band = np.searchsorted(LB, loose, side='right') - 1
    return dict(g=eg, band=band, ok=ok, shape=shape, p11=p11, emp=emp, nlo=nlo, lm=lm, dist=dist, adj=adj, slen=slen,
                sshare=ssum / np.maximum(loose, 1), dup=dup, loose=loose, plm=plm, cc=cc, bi=bi[k], raw=d[bi[k]], rawx=d[bi[k]+1], blen=blen, bshare=bsum / np.maximum(loose, 1), fed=fed), stepdied, ng
def report(name, paths):
    P = collections.defaultdict(list); deaths = 0; steps = 0; g0 = 0; SD = []
    for path in paths:
        for d in chunks(path, 200):
            F, sd, ng = feats(d)
            for k, v in F.items(): P[k].append(v if k != 'g' else v + g0)
            SD.append(sd); g0 += ng
    F = {k: np.concatenate(v) for k, v in P.items()}; SD = np.concatenate(SD)
    gs = np.unique(F['g']); print(f"{name}: {g0} games, {len(gs)} enter the 1024 build, {SD[gs].sum()} die in it ({100*SD[gs].mean():.2f}%), {len(F['g'])} boards")
    print("  band of loose sum | boards per step | empty | loose tiles | largest loose | its distance to the 2048 | adjacent % | snake length | snake share of loose sum | duplicate pairs 64+")
    for b in range(5):
        m = F['band'] == b
        if not m.any(): continue
        print(f"  {BN[b]:>9} | {m.sum()/len(gs):6.1f} | {F['emp'][m].mean():5.2f} | {F['nlo'][m].mean():5.2f} | {F['lm'][m].mean():5.2f} | {F['dist'][m].mean():4.2f} | {100*F['adj'][m].mean():5.1f} | {F['slen'][m].mean():4.2f} | {F['sshare'][m].mean():5.3f} | {F['dup'][m].mean():5.3f}")
    print("  band | builder snake length | its share of the loose sum | its end has an empty or equal neighbour %")
    for b in range(5):
        m = F['band'] == b
        if m.any(): print(f"  {BN[b]:>9} | {F['blen'][m].mean():4.2f} | {F['bshare'][m].mean():5.3f} | {100*F['fed'][m].mean():5.1f}")
    m = F['band'] == 3; first = np.r_[True, F['g'][m][1:] != F['g'][m][:-1]]
    v = F['bshare'][m][first]; g = F['g'][m][first]; out = []
    for a, b in ((0, .6), (.6, .75), (.75, .9), (.9, 2)):
        s_ = (v >= a) & (v < b)
        if s_.sum(): out.append(f"[{a},{b}) {s_.sum()} steps {100*SD[g[s_]].mean():.1f}%")
    print("  death in the step by builder snake share at loose sum 640: " + "; ".join(out))
    for b in (3, 4):
        m = F['band'] == b; first = np.r_[True, F['g'][m][1:] != F['g'][m][:-1]]; g = F['g'][m][first]; f = F['fed'][m][first]; e = F['emp'][m][first]
        print(f"  first board of band {BN[b]}: end fed {f.sum()} steps die {100*SD[g[f]].mean():.1f}%, not fed {(~f).sum()} die {100*SD[g[~f]].mean():.1f}%; empty 0-1 {(e<2).sum()} die {100*SD[g[e<2]].mean():.1f}%, 2+ {(e>=2).sum()} die {100*SD[g[e>=2]].mean():.1f}%; steps reaching the band {len(g)}")
    for b in (1, 3):
        m = F['band'] == b; c = collections.Counter(F['plm'][m].tolist()); t = m.sum()
        print(f"  cell of the largest loose tile, band {BN[b]}: " + ", ".join(f"{k}: {100*v/t:.0f}%" for k, v in c.most_common(6)))
    m = np.flatnonzero(F['band'] == 3)[::40000]
    for i in m[:3]: print("   example " + " / ".join(" ".join(f"{(1<<v) if v else 0:5d}" for v in F['cc'][i][4*r:4*r+4]) for r in range(4)))
    c = collections.Counter(F['shape'][F['ok']].tolist()); tot = F['ok'].sum()
    print("  chain shape (cells of the 8192, 4096, 2048; 16384 at cell 0): " + ", ".join(f"{s>>8},{(s>>4)&15},{s&15}: {100*v/tot:.1f}%" for s, v in c.most_common(6)))
    # death hazard by the state at the first board with loose sum 384 or more
    m = F['band'] == 2; first = np.r_[True, F['g'][m][1:] != F['g'][m][:-1]]
    for key, cuts in (('emp', [0, 3, 5, 7, 17]), ('slen', [0, 2, 3, 4, 11]), ('dist', [0, 2, 3, 4, 9])):
        v = F[key][m][first]; g = F['g'][m][first]; out = []
        for a, b in zip(cuts[:-1], cuts[1:]):
            s = (v >= a) & (v < b)
            if s.sum(): out.append(f"[{a},{b}) {s.sum()} steps {100*SD[g[s]].mean():.1f}%")
        print(f"  death in the step by {key} at loose sum 384: " + "; ".join(out))
    return F, SD
for arg in sys.argv[1:]:
    nm, fs = arg.split('='); report(nm, fs.split(','))
