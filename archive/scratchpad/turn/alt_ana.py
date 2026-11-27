# alternatives on boards 1 to 16 moves before death: replay of the other legal move minus the played move (paired, 4 games, to +512)
import numpy as np, pickle, collections, sys, os
R = 4; N = {0: 'search', 1: 'table, one allowed', 2: 'table changed', 3: 'table kept', 4: 'rel table', 5: 'frame', 6: 'env', 7: 'other'}
TB = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i'}
surv = {}
if os.path.exists('fill.out'):
    for l in open('fill.out'):
        p = l.split('|'); b = p[0].split()[0]; last = p[-1].split(); surv[int(b, 16)] = [float(x) for x in last[1:5]]
rows = np.load('cp.npy')
P = []
for h in sys.argv[1:]:
    pairs = pickle.load(open('alt%s.pkl' % h, 'rb'))
    wp = np.loadtxt('alt%s_played.out' % h, usecols=0).reshape(-1, R).mean(1); wo = np.loadtxt('alt%s_other.out' % h, usecols=0).reshape(-1, R).mean(1)
    for p, a, o in zip(pairs, wp, wo): P.append(p + (a, o))
by = collections.defaultdict(list)
for (i, k, c, li, dp, do, ap, ao, vp, vo) in P: by[i].append((k, c, li, dp, do, vp, vo))
print(len(P), 'pairs on', len(by), 'boards')
G = collections.defaultdict(list); X = collections.defaultdict(list)
for i, L in by.items():
    k, c, li, dp = L[0][:4]; vp = np.mean([x[5] for x in L]); best = max(x[6] for x in L)
    b = int(rows[i][6]); sv = surv.get(b)
    name = N[c] + (' ' + TB[li] if c in (1, 2, 3) else '')
    for key in (('all',), ('k<=2' if k <= 2 else 'k 4-16',), (name,)):
        G[key].append((vp, best, np.mean([x[6] for x in L])))
        if sv is not None:
            alts = [(sv[x[4]], x[6]) for x in L]; s_alt, v_alt = max(alts); s_p = sv[dp]
            X[key].append((s_p, s_alt, vp, v_alt))
for key in sorted(G, key=lambda k: -len(G[k])):
    v = np.array(G[key]); n = len(v)
    line = f"{key[0]:24s} boards {n:4d} | played {100*v[:,0].mean():5.1f} | mean other {100*v[:,2].mean():5.1f} | best other by replay {100*v[:,1].mean():5.1f} (biased up)"
    if key in X:
        x = np.array(X[key]); d = x[:, 3] - x[:, 2]; m = x[:, 1] > x[:, 0] + 0.02
        line += f" | exact-12 survival: played {100*x[:,0].mean():5.1f} best other {100*x[:,1].mean():5.1f}; other better by 2+ pts on {m.sum()} boards, replay there {100*d[m].mean() if m.any() else 0:+.1f} +- {100*d[m].std(ddof=1)/np.sqrt(max(m.sum(),2)) if m.sum()>1 else 0:.1f}"
    print(line)
