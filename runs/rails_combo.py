#!/usr/bin/env python3
"""rails_combo.py: do techniques that lose one by one gain as a chain?

Usage: rails_combo.py play OUT [--configs 600] [--games 400] [--seed 7000] [--base "FLAGS"]
       rails_combo.py fit OUT

play: every configuration switches each technique of the list on with probability one half, plays `games` games of the
rule player with it, and appends one line to OUT: the on/off pattern, then the games that reached the 2048, the 4096, the
8192, the 16384. Every configuration has its own seed, so the luck of the games is independent between configurations.
fit: a logistic fit of the 4096 and of the 8192 on the single techniques and on every pair (ridge), printed as: the
single effects, the pairs whose effect is the largest in either direction, and the best predicted sets of techniques.
A set that looks good here is the best of many, so it must be confirmed on fresh games against the base."""
import subprocess, sys, re, random, math
TECH = [('soft chain', '--soft 1'), ('feed the end', '--feed 1'), ('no small lift', '--lift'), ('drop counts the new tile', '--dropk'),
        ('deficit price', '--wdef 0.1'), ('open top cell price', '--wto 16'), ('way back to the corner', '--wcorner 0.25'),
        ('third-row feeder', '--wst3 0.25'), ('diagonal twin', '--wdiag 0.25'), ('better of two readings', '--par 2'),
        ('reopening', '--reopen'), ('close the turn', '--turnfill'), ('inverted turn price', '--w9 0.25'),
        ('free frame', '--margin 2'), ('drop with one empty cell', '--cwhen 1')]
a = sys.argv[1:]
def opt(k, d): return a[a.index(k) + 1] if k in a else d
out = a[1]
if a[0] == 'play':
    n, games, seed = int(opt('--configs', 600)), int(opt('--games', 400)), int(opt('--seed', 7000))
    base = opt('--base', '--v 13 --ahead 2 --w11 0 --margin 1000 --wpair 0.3333')
    rnd = random.Random(seed)
    for c in range(n):
        on = [rnd.random() < 0.5 for _ in TECH] if c > 0 else [False] * len(TECH)
        flags = ' '.join(f for (_, f), o in zip(TECH, on) if o)
        o = subprocess.run(['target/release/rails', str(games), str(seed + c)] + base.split() + flags.split(), capture_output=True, text=True).stdout
        r = [round(float(re.search(r'reach\s+%d:\s+([0-9.]+)%%' % t, o).group(1)) / 100 * games) for t in (2048, 4096, 8192, 16384)]
        with open(out, 'a') as f: f.write(''.join('1' if x else '0' for x in on) + f" {games} {r[0]} {r[1]} {r[2]} {r[3]}\n")
else:
    import numpy as np
    rows = [l.split() for l in open(out)]; X = np.array([[int(ch) for ch in r[0]] for r in rows], float); G = np.array([int(r[1]) for r in rows], float)
    k = X.shape[1]; pairs = [(i, j) for i in range(k) for j in range(i + 1, k)]
    F = np.hstack([np.ones((len(X), 1)), X, np.stack([X[:, i] * X[:, j] for i, j in pairs], 1)])
    print(f"{len(X)} configurations, {int(G.sum())} games; base alone (first line): 4096 {100 * int(rows[0][3]) / int(rows[0][1]):.1f}%, 8192 {100 * int(rows[0][4]) / int(rows[0][1]):.1f}%")
    for col, name in ((3, '4096'), (4, '8192')):
        Y = np.array([int(r[col]) for r in rows], float); w = np.zeros(F.shape[1]); lam = np.r_[0, np.full(k, 1.0), np.full(len(pairs), 4.0)]
        for _ in range(60):          # Newton steps of the ridge logistic fit
            p = 1 / (1 + np.exp(-F @ w)); g = F.T @ (Y - G * p) - lam * w; H = (F * (G * p * (1 - p))[:, None]).T @ F + np.diag(lam); w += np.linalg.solve(H, g)
        p = 1 / (1 + np.exp(-F @ w)); cov = np.linalg.inv((F * (G * p * (1 - p))[:, None]).T @ F + np.diag(lam)); se = np.sqrt(np.diag(cov))
        print(f"\n== reaching the {name}: effect on the log odds (0.1 is about {2.5 if name == '4096' else 0.6:.1f} points here), with its error ==")
        for i in np.argsort(-w[1:k + 1]): print(f"   {TECH[i][0]:28s} {w[1 + i]:+.3f} +- {se[1 + i]:.3f}")
        pw = w[k + 1:]; ps = se[k + 1:]; order = np.argsort(-np.abs(pw / ps))[:10]
        print("   pairs that differ most from the sum of their parts:")
        for q in order: i, j = pairs[q]; print(f"   {TECH[i][0]} + {TECH[j][0]}: {pw[q]:+.3f} +- {ps[q]:.3f}")
        # the best sets: greedy over all subsets is 2^15 = 32,768, small enough to score all
        best = []
        for m in range(1 << k):
            x = np.array([(m >> i) & 1 for i in range(k)], float); v = w[0] + w[1:k + 1] @ x + sum(pw[q] for q, (i, j) in enumerate(pairs) if x[i] and x[j]); best.append((v, m))
        best.sort(reverse=True)
        print(f"   base predicted {100 / (1 + math.exp(-w[0])):.1f}%; the best predicted sets:")
        for v, m in best[:4]: print(f"   {100 / (1 + math.exp(-v)):.1f}%: " + ', '.join(TECH[i][0] for i in range(k) if (m >> i) & 1))
