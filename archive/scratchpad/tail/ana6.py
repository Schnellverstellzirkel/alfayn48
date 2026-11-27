import pickle, numpy as np, collections, sys
G = sys.argv[1] if len(sys.argv) > 1 else '6'
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/kill.py').read().split('out = open')[0])
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tail/'
V = {}
for l in open(D + f'v{G}.txt'):
    p = l.split()
    if len(p) == 6 and len(p[0]) == 16: V[int(p[0], 16)] = [float(x) for x in p[1:]]
rec = pickle.load(open(D + f'stage{G}.pkl', 'rb'))
enc = lambda t: sum(int(x) << (4 * i) for i, x in enumerate(t))
games = collections.defaultdict(list)
for r in rec: games[r[0]].append(r)
first = []; reg = []; exits = 0; nb = 0; regs_by_game = []
for gid, L in games.items():
    L.sort(key=lambda r: r[1])
    seen = set(); tot = 0.0
    for (g_, t, k, O, A, made, togo) in L:
        if t in seen: continue
        seen.add(t); v = V[enc(O)]; best = v[0]
        d = [dd for dd in range(4) if mv(tuple(O), dd) == tuple(A)]
        nb += 1
        if not d: continue
        q = v[1 + d[0]]
        if q < 0: continue
        r_ = best - q; reg.append(r_); tot += r_
    o0 = L[0]; first.append((V[enc(o0[3])][0], o0[5])); regs_by_game.append(tot)
f = np.array(first); reg = np.array(reg)
print(f"games in the stage {len(f)}, stage boards {nb}")
print(f"exact value at the stage entry (optimal play from there, tail frozen): mean {f[:,0].mean():.4f}")
print(f"real: made the 2048 afterwards {f[:,1].mean():.4f}")
print(f"regret along our path (performance-difference sum; counts frame exits as 0): mean per game {np.mean(regs_by_game):.4f}; boards with regret > 0.001: {(reg>0.001).mean():.3f}, > 0.01: {(reg>0.01).mean():.4f}")
for lo, hi in ((0, 0.9), (0.9, 0.97), (0.97, 0.99), (0.99, 1.01)):
    m = (f[:, 0] >= lo) & (f[:, 0] < hi)
    if m.any(): print(f"  entry value {lo}-{hi}: {m.sum()} games, exact {f[m,0].mean():.3f}, real {f[m,1].mean():.3f}")
