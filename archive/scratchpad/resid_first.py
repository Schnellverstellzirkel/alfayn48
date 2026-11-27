exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/resid_ana.py').read().split('print("check: the sample itself')[0])
NG = len(np.unique(g[s >= 28672]))
def first(name, m):
    m = m & ok
    if m.sum() == 0: print(f"  {name:44s} none"); return
    order = np.lexsort((R['t'][m], g[m])); gm = g[m][order]; f = np.r_[True, gm[1:] != gm[:-1]]
    pm = p[m][order][f]; wm = won[m][order][f]; n = f.sum(); fl = (R['file'][m][order][f] % 2)
    d = pm - wm; se = d.std() / np.sqrt(n)
    h = [d[fl == k].mean() for k in (0, 1)]
    print(f"  {name:44s} games {n:5d} | won {100*wm.mean():5.1f} map {100*pm.mean():5.1f} | map minus won {100*d.mean():+6.2f} +- {100*se:4.2f} (halves {100*h[0]:+6.2f} {100*h[1]:+6.2f}) | {d.sum():6.1f} games = {100*d.sum()/NG:+5.2f} points of P over {NG} games")
LOCN = ['row 1', 'rows 1-2 vertical', 'row 2', 'lower']
for lo, hi in ((16384, 28672), (28672, 32768), (28672, 30720), (30720, 31744), (31744, 32768)):
    print(f"\nFIRST BOARD PER GAME in tile sum {lo} to {hi} (full boards unless said)")
    B0 = (s >= lo) & (s < hi)
    first('full board, any', B0 & full)
    first('fill board, any', B0 & fill)
    for k in (1, 2): first(f'full, merges left {k}', B0 & full & (npairs == k))
    first('full, max not in a corner', B0 & full & ~corner)
    first('any board (sample or full), max not in a corner', B0 & (full | samp) & ~corner)
    first('full, cornered, 8192 not next to it', B0 & full & corner & (O[:, 0, 1] != 13))
    first('any board, cornered, 8192 not next to it', B0 & (full | samp) & corner & (O[:, 0, 1] != 13))
    first('full, cornered, row-1 chain 3 or less', B0 & full & corner & (L <= 3))
    for l in range(4): first(f'full, 1 pair, {LOCN[l]}', B0 & full & corner & (npairs == 1) & (loc == l))
    first('full, 1 pair, rows 1-2 vertical, 2 or 4', B0 & full & corner & (npairs == 1) & (loc == 1) & (pcls == 0))
    first('full, 2+ pairs, nearest rows 1-2 vertical', B0 & full & corner & (npairs >= 2) & (loc == 1))
