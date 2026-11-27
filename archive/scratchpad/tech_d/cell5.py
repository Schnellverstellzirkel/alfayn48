import sys, numpy as np, pickle, collections
sys.path.insert(0, sys.path[0])
src = open(sys.path[0] + '/build.py').read()
exec(src[src.index('def perm'):src.index('CPS =')])
L = np.load(sys.path[0] + '/lab.npz'); win = L['win']
rows = []
for ln in open(sys.path[0] + '/sc_out.txt'):
    a, b = ln.split('|'); w = a.split(); sc = [float(x) for x in b.split() if x != 'nan']
    rows.append((int(w[0]), int(w[1]), int(w[2], 16), max(sc) if sc else 0.0))
# rows from build.py checkpoints (all checkpoints, games once per checkpoint): distinct games with an off-plan build cell
br = np.load(sys.path[0] + '/build_rows.npy'); F = pickle.load(open(sys.path[0] + '/build_feats.pkl', 'rb'))
for lo, hi in ((30720, 31744), (31744, 32641)):
    gs = collections.defaultdict(set)
    for (g, cp, _), f in zip(br, F):
        if lo <= cp < hi and f and f['ok']: gs[f['cell']].add(g)
    allg = set().union(*gs.values())
    for c in (4, 5, 6, 7):
        s = gs[c]; w = np.mean([win[g] for g in s]) if s else np.nan
        print(f"checkpoints {lo}-{hi}: games with the largest loose tile at cell {c} at some checkpoint: {len(s)}, win {100*w:.1f}% +- {100*np.sqrt(w*(1-w)/max(len(s),1)):.1f}")
for st in (30720, 31744, 32256, 32640):
    R = [(g, v, feats(b)) for g, s, b, v in rows if s == st]
    R = [r for r in R if r[2] and r[2]['ok']]
    v = np.array([r[1] for r in R]); w = np.array([win[r[0]] for r in R]); c = np.array([r[2]['cell'] for r in R])
    q = np.quantile(v, np.linspace(0, 1, 6)); bi = np.clip(np.searchsorted(q, v, 'right') - 1, 0, 4)
    for name, m in (('cell 4', c == 4), ('cell 5', c == 5), ('cell 7', c == 7), ('not cell 4', c != 4)):
        if m.sum() < 5 or (~m).sum() < 5: continue
        tot = wsum = var = 0
        for k in range(5):
            a = m & (bi == k); b = ~m & (bi == k)
            if a.sum() == 0 or b.sum() < 3: continue
            pa, pb = w[a].mean(), w[b].mean(); tot += a.sum() * (pa - pb); wsum += a.sum(); var += a.sum()**2 * (max(pa*(1-pa), .05)/a.sum() + max(pb*(1-pb), .05)/b.sum())
        print(f"  stage {st}: {name:>10} {m.sum():4d} win {100*w[m].mean():5.1f} vs {100*w[~m].mean():5.1f}; mean value rank {np.mean(np.argsort(np.argsort(v))[m])/len(v):.2f}; at equal value (5 bins) {100*tot/wsum:+5.1f} +- {100*np.sqrt(var)/wsum:4.1f}")
