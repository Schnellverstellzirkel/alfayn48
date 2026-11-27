#!/usr/bin/env python3
"""lsweep.py: joint random sweep of the layer knobs in the 2048 and 1024 builds (networks agent 2026-11-21, after runs/rails_joint.py).
play OUT N: config 0 = the present player (rung 4), configs 1..N move every knob at once; 1,000 games from r4w_28672_a.bin, seed 7 for all
(common random numbers, so each config pairs game for game with config 0). Knobs (u uniform in [-1, 1]):
  umm, frm, envm: margin M = 10^(3.5 + u) (316 to 31,623 score points; off = never overrule)
  relmin: UMASKRELMIN = 23552 + 7168 u (16384 to 30720; now 16384)
  tbx: on if u > 0 (now on)
fit OUT: paired differences against config 0, then a ridge fit on u, u^2 and pairs; the single slopes, the strongest pairs, the best predicted setting."""
import subprocess, sys, re, random, os
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; M = '/mnt/steamlibrary/g2048math'
K = ['umm', 'frm', 'envm', 'relmin', 'tbx']
def conf(u, c):
    p = f'{S}/ls_{c}.conf'
    with open(p, 'w') as f:
        f.write('. runs/player.conf\nRULE="--plyempty 0:6,1:6,2:5 --cprob 0.05"\n')
        if u is not None:
            f.write(f'UMASKRELMIN={int(23552 + 7168 * u[3])}\nTBX={1 if u[4] > 0 else 0}\n')
    return p
def flags(u):
    return [] if u is None else ['--umm', f'{10 ** (3.5 + u[0]):.0f}', '--frm', f'{10 ** (3.5 + u[1]):.0f}', '--envm', f'{10 ** (3.5 + u[2]):.0f}']
a = sys.argv[1:]; out = a[1]
if a[0] == 'play':
    n = int(a[2]); rnd = random.Random(2867)
    us = [None] + [[rnd.uniform(-1, 1) for _ in K] for _ in range(n)]
    done = set(l.split()[0] for l in open(out)) if os.path.exists(out) else set()
    for c, u in enumerate(us):
        if str(c) in done: continue
        o = f'{S}/ls_{c}.out'
        subprocess.run(['runs/qrun.sh', 'net', '2', '10', '--gpu', '6800', '--shared', 'f94:6', '--', 'env', 'G2048_HUGE=0', f'PLAYER_CONF={conf(u, c)}', f'PLAYER_BIN={M}/bin/luck_v22m',
                        'bash', 'runs/player.sh', '1000', '7', o, f'{M}/pools/r4w_28672_a.bin'] + flags(u), capture_output=True, text=True)
        log = open(o.replace('.out', '.log')).read(); w = re.search(r'32768 ([0-9.]+)% \+- ([0-9.]+) \(pla', log)
        pr = '' if c == 0 else subprocess.run(['python3', 'runs/luckfit.py', f'{S}/ls_0.out', '--pair', o], capture_output=True, text=True).stdout.strip().splitlines()[-1]
        m = re.search(r'luck-adjusted ([+-][0-9.]+) \+- ([0-9.]+) \| plain ([+-][0-9.]+) \+- ([0-9.]+)', pr)
        d = m.groups() if m else ('0', '0', '0', '0')
        with open(out, 'a') as f: f.write(f"{c} " + ' '.join(f'{x:.4f}' for x in (u or [0.0] * len(K))) + f" {w.group(1) if w else 'nan'} {' '.join(d)}\n")
else:
    import numpy as np
    D = np.loadtxt(out); D = D[D[:, 0] > 0]; U = D[:, 1:6]; la, pl = D[:, 7], D[:, 9]
    k = U.shape[1]; pairs = [(i, j) for i in range(k) for j in range(i + 1, k)]
    def design(U): return np.hstack([np.ones((len(U), 1)), U, U ** 2, np.array([U[:, i] * U[:, j] for i, j in pairs]).T])
    for nm, y in (('luck-adjusted', la), ('plain', pl)):
        X = design(U); lam = 2.0; R = np.eye(X.shape[1]) * lam; R[0, 0] = 0
        b = np.linalg.solve(X.T @ X + R, X.T @ y); res = y - X @ b; s2 = res @ res / max(len(y) - X.shape[1], 1)
        cov = s2 * np.linalg.inv(X.T @ X + R); se = np.sqrt(np.diag(cov))
        print(f'== {nm}: {len(y)} configs, mean difference {y.mean():+.2f}, residual sd {np.sqrt(s2):.2f}')
        print('  single slopes (per unit u): ' + ', '.join(f'{K[i]} {b[1 + i]:+.2f} +- {se[1 + i]:.2f} (sq {b[1 + k + i]:+.2f})' for i in range(k)))
        pr = sorted(range(len(pairs)), key=lambda q: -abs(b[1 + 2 * k + q]))[:3]
        print('  strongest pairs: ' + ', '.join(f'{K[pairs[q][0]]}x{K[pairs[q][1]]} {b[1 + 2 * k + q]:+.2f} +- {se[1 + 2 * k + q]:.2f}' for q in pr))
        g = np.random.default_rng(1).uniform(-1, 1, (200000, k)); p = design(g) @ b; j = p.argmax()
        print(f'  best predicted in the box: {p[j]:+.2f} at ' + ', '.join(f'{K[i]} {g[j, i]:+.2f}' for i in range(k)))
    for l in open(out): print('  ' + l.strip())
