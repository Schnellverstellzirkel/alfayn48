# techniques agent: read the rollouts of tech_rpool (records file, luck --out file, R)
import sys, numpy as np, collections
exec(open(sys.argv[0].replace('tech_rana.py','tech_view.py')).read().split("gi = int")[0])
recs = [list(map(int, l.split())) for l in open(sys.argv[1])]
W = np.loadtxt(sys.argv[2], ndmin=2)[:, 0]; R = int(sys.argv[3]); n = len(W) // R
recs = recs[:n]; W = W[:n * R].reshape(n, R).mean(1)
by = collections.defaultdict(list)
for r, w in zip(recs, W): by[(r[0], r[1])].append((r, w))
D = ['left', 'right', 'up', 'down']
gaps = []; out = []
for k, v in by.items():
    if len(v) < 2: continue
    pl = [x for x in v if x[0][6]]
    if not pl: continue
    pw = pl[0][1]; alt = max((x for x in v if not x[0][6]), key=lambda x: x[1])
    se = np.sqrt(max(pw*(1-pw), 1/R)/R + max(alt[1]*(1-alt[1]), 1/R)/R)
    gaps.append((alt[1] - pw, se, k, pl[0][0], alt[0], pw, alt[1]))
gaps.sort(key=lambda x: -x[0] / x[1])
print(len(gaps), "boards; mean played", np.mean([g[5] for g in gaps]).round(3), "mean best alternative", np.mean([g[6] for g in gaps]).round(3))
z = np.array([g[0] / g[1] for g in gaps]); print("z of best alternative minus played: >2:", (z > 2).sum(), ">3:", (z > 3).sum(), "< -2:", (z < -2).sum())
print("sum of gaps with z > 2.5 (win share the player leaves, per board):", round(sum(g[0] for g in gaps if g[0] / g[1] > 2.5), 2))
for g in gaps[:int(sys.argv[4])]:
    d, se, k, rp, ra, pw, aw = g
    b = rp[3]; R4 = [rows(b), rows(rp[5]), rows(ra[5])]
    print(f"lost game {k[0]} move {k[1]} ({rp[2]} before death) sum {tsum(b)}: played {D[rp[4]]} {pw:.2f}, better {D[ra[4]]} {aw:.2f} (z {d/se:.1f})")
    for r in range(4): print('   '.join(x[r] for x in R4))
