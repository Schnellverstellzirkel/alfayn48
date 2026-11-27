# f4f.py (Lean 2026-11-27, coordinator 16:35): at the decisions that lead to a certain-death afterstate (K1), what are the other legal
# moves: inside sqX's list or leaving it (valued 0 by the solve), and what value does the table give them? Step 1 (no argument): write
# the boards. Step 2 (argument: the dropstat probe output): join kinds (real frame) with the probe's move values (turned frame).
import numpy as np, collections, pickle, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'; rows = pickle.load(open(f'{L}/f4_path.pkl', 'rb'))
K = [(r[0], r[1], r[2], r[3]) for r in rows if r[4] == 1]
if len(sys.argv) == 1:
    open(f'{L}/f4_k1_boards.txt', 'w').write('\n'.join(f"{b:016x}" for b in sorted({k[3] for k in K})) + '\n'); print(len({k[3] for k in K}), 'distinct boards before a K1 move'); sys.exit()
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(int(v) << (4 * i) for i, v in enumerate(c))
def fsym(b, k):
    g = np.array(nibs(b)).reshape(4, 4)
    if k & 4: g = g.T
    if k & 1: g = g[:, ::-1]
    if k & 2: g = g[::-1, :]
    return pack(g.reshape(-1))
def slide(row):
    t = [v for v in row if v]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):  # 0 left, 1 right, 2 up, 3 down
    g = np.array(nibs(b)).reshape(4, 4)
    if d >= 2: g = g.T
    o = np.array([slide(list(r)) if d in (0, 2) else slide(list(r[::-1]))[::-1] for r in g])
    if d >= 2: o = o.T
    return pack(o.reshape(-1))
V = {}
for l in open(f'{L}/sqX_xv_probe.txt'):
    p = l.split(); v = float(p[1])
    if v == v: V[int(p[0], 16)] = (v, [float(p[2]), float(p[3]), float(p[4]), float(p[5])], int(p[6]))
KIND = {}
for l in open(sys.argv[1]):
    p = l.split(); b = int(p[0], 16); i = p.index('kinds'); j = p.index('|'); KIND[b] = {'LRUD'.index(q[0]): q[1] for q in p[i + 1:j]}
nm = 'LRUD'; bad = 0; n = 0; other = collections.Counter(); best = collections.Counter(); bv = []; pv = []; exits_pos = 0; sample = []
ovals = collections.defaultdict(list)
for (g, k, x, b) in K:
    if b not in V or b not in KIND: continue
    v, mvv, turn = V[b]; tb = fsym(b, turn); ty = [mv(tb, d) for d in range(4)]
    if any((ty[d] == tb) != (mvv[d] < 0) for d in range(4)): bad += 1; continue
    real = {}
    for d in range(4):
        y = mv(b, d)
        if y == b: continue
        fy = fsym(y, turn); d2 = [q for q in range(4) if ty[q] == fy and ty[q] != tb]
        if not d2: bad += 1; break
        real[d] = (y, mvv[d2[0]], KIND[b].get(d, '?'))
    else:
        played = [d for d in real if real[d][0] == x]
        if not played: bad += 1; continue
        n += 1; pv.append(real[played[0]][1]); oth = [(real[d][1], real[d][2], d) for d in real if d != played[0]]
        for val, kd, d in oth: other[kd] += 1; ovals[kd].append(val)
        if oth:
            val, kd, d = max(oth); best[kd] += 1; bv.append(val)
            if kd == 'X': sample.append((b, d, played[0], g, k))
print(f"{n} K1 decisions joined ({bad} dropped on a mismatch). Played move's value {np.mean(pv):.4f}.")
tot = sum(other.values()); print(f"other legal moves: {tot} ({tot / n:.2f} a decision): " + ", ".join(f"{kd}: {c} ({c / tot:.3f}), table value mean {np.mean(ovals[kd]):.4f}, exactly 0 in {np.mean(np.array(ovals[kd]) == 0):.3f}" for kd, c in other.most_common()))
print("  (I inside the list, X leaves the list, W/w target made, C/c cascade shortcut)")
print(f"best other move: " + ", ".join(f"{kd}: {c} ({c / n:.3f})" for kd, c in best.most_common()) + f"; its value mean {np.mean(bv):.4f}, under 0.01 in {np.mean(np.array(bv) < 0.01):.3f}, 0.01 to 0.5 in {np.mean((np.array(bv) >= 0.01) & (np.array(bv) < 0.5)):.3f}, 0.5 and more in {np.mean(np.array(bv) >= 0.5):.3f}")
ins = np.array(ovals['I']); print(f"inside moves' exact values: under 0.01 {np.mean(ins < 0.01):.3f}, 0.01 to 0.3 {np.mean((ins >= 0.01) & (ins < 0.3)):.3f}, 0.3 to 0.7 {np.mean((ins >= 0.3) & (ins < 0.7)):.3f}, 0.7 and more {np.mean(ins >= 0.7):.3f}")
pickle.dump(sample, open(f'{L}/f4_k1_exitbest.pkl', 'wb')); print(len(sample), 'decisions where the best other move leaves the list')
