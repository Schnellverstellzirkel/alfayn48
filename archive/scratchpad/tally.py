# tally.py: whole-player rule-minus-base tally by inverse variance: fixed groups of seeds 3 to 10, then one fit per seed 11 on
import subprocess, sys, re, os
S = os.path.dirname(os.path.abspath(__file__))
G = [("3-5", 1.64, 0.54, 0.88, 0.70), ("6-9", 0.83, 0.43, -0.01, 0.59), ("10", 2.45, 0.99, 1.65, 1.18)]
rows = []
for sd in range(11, 21):
    if not (os.path.exists(f"{S}/wpn_rule_{sd}_b.out") and os.path.exists(f"{S}/wpn_base_{sd}_b.out")): continue
    t = open(f"{S}/wpn_rule_{sd}.txt").read() if os.path.exists(f"{S}/wpn_rule_{sd}.txt") else ""
    if f"rule seed {sd}:" not in t: continue
    o = subprocess.run(["python3", "runs/speed_splitfit.py", f"{S}/wpn_rule_{sd}", "6", "--pair", f"{S}/wpn_base_{sd}"], capture_output=True, text=True, cwd="/home/amipo/workspace/Glass-of-water/g2048").stdout
    m = re.search(r"second minus first: ([-+][\d.]+) \+- ([\d.]+) luck-adjusted.*plain paired ([-+][\d.]+) \+- ([\d.]+)", o)
    if m: a, ea, p, ep = map(float, m.groups()); rows.append((str(sd), -a, ea, -p, ep))
def comb(k):
    w = [1 / r[k + 1] ** 2 for r in G + rows]; v = [r[k] for r in G + rows]
    return sum(x * y for x, y in zip(w, v)) / sum(w), sum(w) ** -0.5
(la, lae), (pl, ple) = comb(1), comb(3)
last = rows[-1] if rows else None
print(f"{len(rows) + 8} seeds | last seed {last[0]}: {last[1]:+.2f} +- {last[2]:.2f} luck-adjusted, plain {last[3]:+.2f} +- {last[4]:.2f}" if last else "no new seed")
print(f"TALLY {la:+.2f} +- {lae:.2f} luck-adjusted | plain paired {pl:+.2f} +- {ple:.2f}")
