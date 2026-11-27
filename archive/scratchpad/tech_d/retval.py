import sys, numpy as np
L = np.load(sys.path[0] + '/lab.npz'); win = L['win']
R = []
for ln in open(sys.path[0] + '/ret_out.txt'):
    a, b = ln.split('|'); w = a.split(); sc = [float(x) for x in b.split() if x != 'nan']
    R.append((int(w[0]), int(w[1]), int(w[4]), max(sc) if sc else 0.0))
for lag in (0, 16):
    r = [x for x in R if x[1] == lag]; g = np.array([x[0] for x in r]); c = np.array([x[2] for x in r]) == 1; v = np.array([x[3] for x in r]); W = win[g]
    rk = np.argsort(np.argsort(v)) / len(v)
    print(f"t+{lag}: value rank of off-corner boards {rk[~c].mean():.2f} (corner {rk[c].mean():.2f}); value AUC for the win {np.mean([(a > b) + 0.5 * (a == b) for a in v[W] for b in v[~W]]):.3f}")
    for nb in (3, 5):
        q = np.quantile(v, np.linspace(0, 1, nb + 1)); bi = np.clip(np.searchsorted(q, v, 'right') - 1, 0, nb - 1)
        tot = wsum = var = 0
        for k in range(nb):
            a = ~c & (bi == k); b = c & (bi == k)
            if a.sum() == 0 or b.sum() < 3: continue
            pa, pb = W[a].mean(), W[b].mean(); tot += a.sum() * (pa - pb); wsum += a.sum(); var += a.sum()**2 * (max(pa*(1-pa), .05)/a.sum() + max(pb*(1-pb), .05)/b.sum())
        print(f"   off corner minus corner at equal value ({nb} bins): {100*tot/wsum:+.1f} +- {100*np.sqrt(var)/wsum:.1f} (plain {100*(W[~c].mean()-W[c].mean()):+.1f})")
