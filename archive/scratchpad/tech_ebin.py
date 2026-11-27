# techniques agent: does the steering key split the entry rollouts inside bins of the rung-3 search value?
import sys, numpy as np
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_efeat.py').read()
exec(src.split('print(n, "entry')[0])
q = []
for l in open(sys.argv[4]):
    sc = [float(x) for x in l.split('|')[1].split() if x != 'nan']; q.append(max(sc) if sc else -1e9)
q = np.array(q[:n]); K = np.array([min(feats(int(e[2], 16))['steer key (0-3)'], 2) for e in ent])
nb_ = int(sys.argv[5]) if len(sys.argv) > 5 else 5
edges = np.quantile(q, np.linspace(0, 1, nb_ + 1)); bi = np.clip(np.searchsorted(edges, q, side='right') - 1, 0, nb_ - 1)
print(f"corr(search value, rollout value) {np.corrcoef(q, V)[0,1]:.3f}; key split overall: " + " | ".join(f"key {k}: {V[K==k].mean():.3f} (n {np.sum(K==k)})" for k in range(3)))
tot = []
for b in range(nb_):
    m = bi == b; s = f"value bin {b} [{edges[b]:.0f}, {edges[b+1]:.0f}] rollout {V[m].mean():.3f}:"
    for k in range(3):
        mm = m & (K == k)
        if mm.sum(): s += f" | key {k}: {V[mm].mean():.3f} +- {V[mm].std(ddof=1)/np.sqrt(max(mm.sum(),2)-1) if mm.sum()>1 else 0:.3f} (n {mm.sum()})"
    lo, hi = m & (K < 2), m & (K == 2)
    if lo.sum() > 1 and hi.sum() > 1:
        d = V[hi].mean() - V[lo].mean(); se = np.sqrt(V[hi].var(ddof=1)/hi.sum() + V[lo].var(ddof=1)/lo.sum()); tot.append((d, se)); s += f" || key 2 minus key 0-1: {d*100:+.1f} +- {se*100:.1f} pts"
    print(s)
w = np.array([1/se**2 for d, se in tot]); dd = np.array([d for d, se in tot])
print(f"inside the value bins, key 2 minus key 0-1, weighted: {(w*dd).sum()/w.sum()*100:+.1f} +- {100/np.sqrt(w.sum()):.1f} pts")
