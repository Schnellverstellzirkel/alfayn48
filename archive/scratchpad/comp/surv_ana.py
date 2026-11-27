import numpy as np, pickle
sets = ['ours b30720', 'd8 b30720', 'ours band', 'd8 band']; L = open('all.surv').read().split('\n')
comp = pickle.load(open('comp.pkl', 'rb'))
for k, nm in enumerate(sets):
    rows = [l for l in L[4000 * k: 4000 * (k + 1)] if l.strip()]
    if not rows: continue
    for seg, n in ((1, 6), (2, 10)):
        v = np.array([max(float(x) for x in l.split('|')[seg].split()[1:5]) for l in rows])
        print(f"{nm:12s} n={n:2d} boards {len(v):4d} | mean best survival {100*v.mean():6.2f} | under 99% {100*(v<0.99).mean():5.1f}% | under 90% {100*(v<0.9).mean():5.1f}% | under 50% {100*(v<0.5).mean():5.1f}% | danger mass (1 - survival) {100*(1-v).mean():.3f}")
