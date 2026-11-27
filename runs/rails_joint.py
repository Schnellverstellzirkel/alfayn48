#!/usr/bin/env python3
"""rails_joint.py: tune the weights of the line book TOGETHER (the user's point of 2026-11-18: techniques work in chains;
a search one weight at a time cannot see weights that only gain when moved together).

Usage: rails_joint.py play OUT [--configs 150] [--games 300] [--seed 8000] [--base "FLAGS"] [--spread 0.5]
       rails_joint.py fit OUT

play: every configuration multiplies each weight of the list by exp(u), u uniform in [-spread, spread], all at once, plays
`games` games and appends to OUT: the u of each weight, the games, and those that reached the 4096, 8192, 16384, 32768.
The first configuration is the present setting (all u = 0).
fit: a logistic fit of the 8192 and of the 16384 on the u, their squares and their pairwise products (ridge); prints the
single slopes, the strongest pairs, and the predicted best setting inside the sampled box, as flags to confirm on fresh games."""
import subprocess, sys, re, random, math
W = [('--mempty', 270.0), ('--mmerge', 700.0), ('--mmono', 31.33), ('--msum', 11.0), ('--msmooth', 600.0)]
a = sys.argv[1:]
def opt(k, d): return a[a.index(k) + 1] if k in a else d
out = a[1]
if a[0] == 'play':
    n, games, seed, spread = int(opt('--configs', 150)), int(opt('--games', 300)), int(opt('--seed', 8000)), float(opt('--spread', 0.5))
    base = opt('--base', '--v 30 --ahead 5 --pcut 1e-2')
    rnd = random.Random(seed)
    for c in range(n):
        u = [rnd.uniform(-spread, spread) if c > 0 else 0.0 for _ in W]
        flags = ' '.join(f"{k} {v * math.exp(x):.5g}" for (k, v), x in zip(W, u))
        o = subprocess.run(['target/release/rails', str(games), str(seed + c)] + base.split() + flags.split(), capture_output=True, text=True).stdout
        r = [round(float(re.search(r'reach\s+%d:\s+([0-9.]+)%%' % t, o).group(1)) / 100 * games) for t in (4096, 8192, 16384, 32768)]
        with open(out, 'a') as f: f.write(' '.join(f"{x:.4f}" for x in u) + f" {games} {r[0]} {r[1]} {r[2]} {r[3]}\n")
else:
    import numpy as np
    D = np.loadtxt(out); k = len(W); U = D[:, :k]; G = D[:, k]; pairs = [(i, j) for i in range(k) for j in range(i + 1, k)]
    F = np.hstack([np.ones((len(U), 1)), U, U * U, np.stack([U[:, i] * U[:, j] for i, j in pairs], 1)])
    print(f"{len(U)} settings, {int(G.sum())} games; present setting (first line): 8192 {100 * D[0, k + 2] / G[0]:.1f}%, 16384 {100 * D[0, k + 3] / G[0]:.1f}%")
    for col, name in ((k + 2, '8192'), (k + 3, '16384')):
        Y = D[:, col]; w = np.zeros(F.shape[1]); lam = np.r_[0, np.full(k, 0.5), np.full(k, 2.0), np.full(len(pairs), 2.0)]
        for _ in range(80):
            p = 1 / (1 + np.exp(-F @ w)); g = F.T @ (Y - G * p) - lam * w; H = (F * (G * p * (1 - p))[:, None]).T @ F + np.diag(lam); w += np.linalg.solve(H, g)
        p = 1 / (1 + np.exp(-F @ w)); se = np.sqrt(np.diag(np.linalg.inv((F * (G * p * (1 - p))[:, None]).T @ F + np.diag(lam))))
        print(f"\n== reaching the {name} (log odds per unit of log weight) ==")
        for i in range(k): print(f"   {W[i][0]:10s} slope {w[1 + i]:+.3f} +- {se[1 + i]:.3f}   curvature {w[1 + k + i]:+.3f} +- {se[1 + k + i]:.3f}")
        pw = w[1 + 2 * k:]; ps = se[1 + 2 * k:]
        for q in np.argsort(-np.abs(pw / ps))[:4]: i, j = pairs[q]; print(f"   pair {W[i][0]} with {W[j][0]}: {pw[q]:+.3f} +- {ps[q]:.3f}")
        # best point of the fitted surface inside the sampled box (grid of 7 values per weight)
        box = float(np.abs(U).max()); grid = np.linspace(-box, box, 7); best = (-1e9, None)
        import itertools
        for u in itertools.product(grid, repeat=k):
            u = np.array(u); f = np.r_[1, u, u * u, [u[i] * u[j] for i, j in pairs]]; v = f @ w
            if v > best[0]: best = (v, u)
        print(f"   present setting predicted {100 / (1 + math.exp(-w[0])):.1f}%; best in the box {100 / (1 + math.exp(-best[0])):.1f}% at: " + ' '.join(f"{W[i][0]} {W[i][1] * math.exp(best[1][i]):.4g}" for i in range(k)))
