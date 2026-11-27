import pickle, re, numpy as np
items = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_lead.pkl', 'rb')); R = 3
w = np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_L.out', usecols=0)
blocks = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_leadmvals.txt').read().split('board ')[1:]; assert len(blocks) == len(items)
for kk in (2, 3):
    rows = []
    for e, blk in zip(items, blocks):
        if e['k'] != kk: continue
        sc = {int(m.group(1)): float(m.group(2)) for m in re.finditer(r'move (\d): 3-ply\s+(\S+)', blk)}
        wr = {d: w[i:i + R].mean() for d, i in e['moves'].items()}
        alts = [d for d in wr if d != e['played']]
        if not alts: rows.append((wr[e['played']], np.nan, np.nan, np.nan, np.nan, 0)); continue
        bf = max(alts, key=lambda d: sc[d]); fk = [d for d in alts if e['frame'][d]]
        bfk = max(fk, key=lambda d: sc[d]) if fk else None
        rows.append((wr[e['played']], wr[bf], max(wr[d] for d in alts), np.mean([wr[d] for d in alts]), wr[bfk] if bfk is not None else np.nan, len(alts)))
    a = np.array(rows); n = len(a); pl = a[:, 0]
    print(f"{kk} moves before the onset: {n} boards, the played move wins {100*pl.mean():.1f}%, boards with no other legal move {int((a[:,5]==0).sum())}")
    for j, nm in ((1, "f94 3-ply's best other move"), (4, "f94 3-ply's best other move that keeps the frame"), (3, 'mean of the other moves'), (2, 'best other move by the replay (biased up)')):
        m = ~np.isnan(a[:, j]); d = a[m, j] - pl[m]
        print(f"   {nm:50s} {m.sum():4d} boards | wins {100*a[m,j].mean():5.1f}% | minus played {100*d.mean():+6.2f} +- {100*d.std(ddof=1)/np.sqrt(m.sum()):.2f}")
