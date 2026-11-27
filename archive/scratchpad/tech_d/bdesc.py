# techniques agent D: plain description of the 2048 (A) and 1024 (B) build steps, dying against completed
import sys, numpy as np
L = dict(np.load(sys.path[0] + '/steps.npz'))
def grp(s):
    m0 = (L['step'] == s) & (L['tin'] == 0)
    g = L['g'][m0]; died = L['died'][m0].astype(bool); won = L['won'][m0].astype(bool)
    return g, died, won
def at(s, frac=None, tin=None, sumx=None):
    """row index per step: at a fraction of the step, at a move index, or at the first board with tile sum >= sumx"""
    m = L['step'] == s; ix = np.flatnonzero(m); g = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(g) != 0]); ends = np.r_[first[1:], len(ix)]
    res = []
    for a, b in zip(first, ends):
        n = b - a
        if frac is not None: k = a + min(int(frac * n), n - 1)
        elif tin is not None: k = a + tin if tin < n else -1
        else:
            q = np.flatnonzero(L['sum'][ix[a:b]] >= sumx); k = a + q[0] if len(q) else -1
        res.append(ix[k] if k >= 0 else -1)
    return np.array(res)
def cell(v): return f"{v:2d}"
for s, name, tgt in ((0, 'build of the 2048 (16384 8192 4096 in the top row, 2048 built at cell 3)', 2048), (1, 'build of the 1024 (top row full, 1024 built at cell 4 under the 16384)', 1024)):
    g, died, won = grp(s); n = len(g)
    print(f"\n=== {name}: {n} steps; died in the step {died.sum()}, completed and won {((~died) & won).sum()}, completed and lost later {((~died) & ~won).sum()}")
    ent = at(s, frac=0.0); endr = at(s, frac=1.0)
    sd = L['sum'][endr][died]
    print(f"  deaths by tile sum: below 29696 {np.sum(sd < 29696)}, 29696-30719 {np.sum((sd >= 29696) & (sd < 30720))}, 30720-31743 {np.sum((sd >= 30720) & (sd < 31744))}")
    G = {'died': died, 'completed, won': (~died) & won, 'completed, lost later': (~died) & ~won}
    def show(title, rows, feats):
        print(f"  -- {title}")
        for k, msk in G.items():
            r = rows[msk]; r = r[r >= 0]
            if not len(r): continue
            parts = []
            for f, fn in feats:
                v = fn(r); parts.append(f"{f} {v:.2f}")
            print(f"     {k:<22} n={len(r):4d} | " + ', '.join(parts))
    F = [('empty', lambda r: L['emp'][r].mean()), ('in formation', lambda r: L['inform'][r].mean()),
         ('largest loose (exp)', lambda r: L['L1'][r].mean()), ('build cell holds it', lambda r: (L['bcell'][r] == 1).mean()),
         ('build cell smaller tile', lambda r: (L['bcell'][r] == 2).mean()), ('build cell empty', lambda r: (L['bcell'][r] == 0).mean()),
         ('feeder length', lambda r: L['flen'][r].mean()), ('feeder sum/target', lambda r: L['fsum'][r].mean() / tgt),
         ('rows 3-4 tiles', lambda r: L['r23n'][r].mean()), ('rows 3-4 max (exp)', lambda r: L['r23max'][r].mean()), ('rows 3-4 tiles >=64', lambda r: L['r23ge64'][r].mean()),
         ('row 2 full', lambda r: L['r2full'][r].mean()), ('stranded', lambda r: L['strand'][r].mean()), ('stranded in rows 1-2', lambda r: L['strand01'][r].mean()),
         ('excess', lambda r: L['excess'][r].mean()), ('legal', lambda r: L['legal'][r].mean()), ('chain-keeping moves', lambda r: L['keep'][r].mean())]
    show('at the entry of the step', ent, F)
    for fr in (0.1, 0.25, 0.5):
        show(f'at {int(fr*100)}% of the step', at(s, frac=fr), F)
    if s == 0: show('first board at tile sum 29696 (the first 1024 is on the board)', at(s, sumx=29696), F)
    else: show('first board at tile sum 31232 (half the 1024)', at(s, sumx=31232), F)
    # cell of the largest loose tile at 25%
    r25 = at(s, frac=0.25)
    for k, msk in G.items():
        r = r25[msk]; r = r[r >= 0]; vals, cnts = np.unique(L['L1cell'][r], return_counts=True); o = np.argsort(-cnts)[:5]
        print(f"     {k:<22} largest loose tile at 25%, cell: " + ', '.join(f"{vals[i]} {cnts[i]/len(r):.2f}" for i in o))
    # whole step
    m = L['step'] == s; ix = np.flatnonzero(m); gg = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(gg) != 0]); ends = np.r_[first[1:], len(ix)]
    mv = ends - first
    chosen = (L['brk'][ix] == 1) & (L['keep'][ix] > 0); forced = (L['brk'][ix] == 1) & (L['keep'][ix] == 0)
    nch = np.add.reduceat(chosen.astype(int), first); nfo = np.add.reduceat(forced.astype(int), first)
    minemp = np.minimum.reduceat(L['emp'][ix], first); low = np.add.reduceat((L['emp'][ix] <= 1).astype(int), first)
    print("  -- whole step")
    for k, msk in G.items():
        print(f"     {k:<22} moves {mv[msk].mean():6.0f} (median {np.median(mv[msk]):.0f}) | chosen breaks {nch[msk].mean():.2f}, share with one {np.mean(nch[msk] > 0):.2f} | forced {nfo[msk].mean():.2f} | min empty {minemp[msk].mean():.2f} | share of moves at 0-1 empty {np.mean(low[msk] / mv[msk]):.3f}")
    # first chosen break
    print("  -- first chosen break (a chain-keeping move existed)")
    for k, msk in G.items():
        rows = []
        for a, b, mk in zip(first, ends, msk):
            if not mk: continue
            q = np.flatnonzero(chosen[a:b])
            if len(q): rows.append((a, b, a + q[0]))
        if not rows: continue
        R = np.array([ix[x[2]] for x in rows]); fr = np.array([(x[2] - x[0]) / (x[1] - x[0]) for x in rows]); left = np.array([x[1] - x[2] for x in rows])
        pre = np.array([L['emp'][ix[max(x[0], x[2] - 10):x[2]]].mean() if x[2] > x[0] else np.nan for x in rows])
        sp = L['spawncell'][R]; sc_v, sc_n = np.unique(sp, return_counts=True); o = np.argsort(-sc_n)[:4]
        print(f"     {k:<22} n={len(R):3d} | at {np.mean(fr):.2f} of the step, {np.median(left):.0f} moves before its end (median) | sum {L['sum'][R].mean():.0f} | empty {L['emp'][R].mean():.2f} "
              f"(10 boards before {np.nanmean(pre):.2f}) | legal {L['legal'][R].mean():.2f}, chain-keeping {L['keep'][R].mean():.2f} | stranded {L['strand'][R].mean():.2f} | "
              f"build cell holds largest {np.mean(L['bcell'][R]==1):.2f} | rows 3-4 tiles {L['r23n'][R].mean():.2f} | spawn cell before: " + ', '.join(f"{sc_v[i]} {sc_n[i]/len(R):.2f}" for i in o))
