#!/usr/bin/env python3
"""rails_tune.py: coordinate search over the weights of the technique book, by play.

Usage: rails_tune.py [--base "FLAGS"] [--games 4000] [--seed 9000] [--sweeps 3] [--log FILE] [--weights "FLAG V ..."] [--step 1.5]

For each weight in turn: play the present setting, the weight times 1.5 and the weight divided by 1.5 (`games` games each,
same seeds). The measure is the share of games that reach the 4096 plus the share that reach the 8192. A change is taken
only if it is ahead by 2 standard errors and stays ahead by 1 standard error on `games` fresh games (the best of several
is flattered, so it must repeat). Every step is appended to the log. The present setting is printed at the end of each
sweep. Runs inside one planner job: `runs/qrun.sh tech 4 2 --smt -- python3 runs/rails_tune.py ...`."""
import subprocess, sys, re, math, time
a = sys.argv[1:]
def opt(k, d): return a[a.index(k) + 1] if k in a else d
base = opt('--base', '--v 13 --ahead 3 --no4 2 --w11 0 --margin 1000')
games, seed, sweeps, log = int(opt('--games', 4000)), int(opt('--seed', 9000)), int(opt('--sweeps', 3)), opt('--log', 'runs/rails_tune.log')
W = {'--w2': 0.5, '--wpair': 0.3333, '--wempabs': 8.0, '--w8': 1.0, '--coff': 0.9, '--cdisc': 0.97, '--off': 0.5, '--off1': 1.0, '--wst': 0.5}
CAP = {'--coff': 0.97, '--cdisc': 1.0, '--off': 1.0, '--off1': 1.0, '--wst': 0.7}
# --weights "FLAG VALUE FLAG VALUE ...": another list of weights to search (for example the monotone lines of version 30)
if '--weights' in a:
    t = opt('--weights', '').split(); W = {t[i]: float(t[i + 1]) for i in range(0, len(t), 2)}; CAP = {}
STEP = float(opt('--step', 1.5))
def flags(w): return ' '.join(f"{k} {v:.4g}" for k, v in w.items())
def play(w, s):
    out = subprocess.run(['target/release/rails', str(games), str(s)] + base.split() + flags(w).split(), capture_output=True, text=True).stdout
    r = [float(re.search(r'reach\s+%d:\s+([0-9.]+)%%' % t, out).group(1)) / 100 for t in (2048, 4096, 8192, 16384)]
    return r
def m(r): return r[1] + r[2]
def se(r): return math.sqrt((r[1] * (1 - r[1]) + r[2] * (1 - r[2]) + 2 * r[2] * (1 - r[1])) / games)   # reaching the 8192 implies the 4096
def say(t):
    with open(log, 'a') as f: f.write(time.strftime('%m-%d %H:%M ') + t + '\n')
    print(t, flush=True)
say(f"start | base {base} | {games} games per arm | {flags(W)}")
for sw in range(sweeps):
    for k in list(W):
        seed += 1; r0 = play(W, seed); best = None
        for f in (STEP, 1 / STEP):
            w = dict(W); w[k] = min(W[k] * f, CAP.get(k, 1e9))
            if w[k] == W[k]: continue
            r = play(w, seed); z = (m(r) - m(r0)) / math.sqrt(se(r) ** 2 + se(r0) ** 2)
            say(f"  {k} {W[k]:.4g} -> {w[k]:.4g}: {100 * r[1]:.2f} {100 * r[2]:.2f} against {100 * r0[1]:.2f} {100 * r0[2]:.2f} ({z:+.1f} se)")
            if z >= 2 and (best is None or z > best[0]): best = (z, w)
        if best:
            seed += 1; r0, r = play(W, seed), play(best[1], seed); z = (m(r) - m(r0)) / math.sqrt(se(r) ** 2 + se(r0) ** 2)
            say(f"  confirm {k} -> {best[1][k]:.4g}: {100 * r[1]:.2f} {100 * r[2]:.2f} against {100 * r0[1]:.2f} {100 * r0[2]:.2f} ({z:+.1f} se) {'TAKEN' if z >= 1 else 'not taken'}")
            if z >= 1: W = best[1]
    say(f"sweep {sw + 1} done | {flags(W)}")
