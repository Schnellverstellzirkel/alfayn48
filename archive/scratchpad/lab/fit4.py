# Online TD(0) fine-tune of an n-tuple prior on a mix of game files (3x3 to 512, builds of the 64 and 32).
# usage: fit4.py OUT.bin PRIOR.bin NGAMES ETA EPOCHS FILE:SHARE [FILE:SHARE ...]
#   ETA = move of V(s) per unit of TD error (per-weight step ETA / 25: 24 tuple entries and the bias).
#   env DRAW = d: games d*n_k .. (d+1)*n_k - 1 of file k, n_k = NGAMES * SHARE_k.
# Semi-gradient TD(0) in each game's order, games shuffled each pass; the target after the last state in the builds is
# the outcome; V is clipped to [0, 1] in the targets.
import sys, os, numpy as np
out, prior, N, eta, ep = sys.argv[1], sys.argv[2], int(float(sys.argv[3])), float(sys.argv[4]), int(sys.argv[5])
srcs = [(a.rsplit(':', 1)[0], eval(a.rsplit(':', 1)[1])) for a in sys.argv[6:]]
L = os.path.dirname(os.path.abspath(__file__)); d = int(os.environ.get('DRAW', '0'))
src = open(f"{L}/fit3.py").read(); exec(src[src.index('maps = '):src.index('P = 12001')]); exec(src[src.index('def load('):src.index('parts = []')])
games = []
for f, sh in srcs:
    nk = int(round(N * sh)); gi, st, s, w = load(f); off = d * nk
    sel = (gi >= off) & (gi < off + nk) & (st >= 0); gi, s, w = gi[sel], s[sel], w[sel]
    if len(gi) == 0: continue
    F = feats(s); cuts = np.nonzero(np.r_[True, gi[1:] != gi[:-1]])[0]; cuts = np.r_[cuts, len(gi)]
    for a, b in zip(cuts[:-1], cuts[1:]): games.append((F[a:b], w[a]))
x = np.fromfile(prior).copy(); al = eta / 25.0; rng = np.random.default_rng(100 + d)
for e in range(ep):
    for gk in rng.permutation(len(games)):
        Fg, win = games[gk]; n = len(Fg)
        vn = None
        for t in range(n):
            f = Fg[t]; v = x[0] + x[f].sum()
            if t + 1 < n: y = min(1.0, max(0.0, x[0] + x[Fg[t + 1]].sum()))
            else: y = win
            dl = al * (y - v); x[0] += dl; np.add.at(x, f, dl)
z = np.load(f"{L}/fit_states.npz"); Sv, R = z['S'], z['R']; vs, m = R[:, 1], R[:, 3]
rr = np.random.default_rng(3); te = rr.choice(len(Sv), size=200000, p=m / m.sum())
pred = np.clip(x[0] + x[feats(Sv[te])].sum(1), 0, 1); er = pred - vs[te]; lo = vs[te] < 0.3
x0 = np.fromfile(prior); p0 = np.clip(x0[0] + x0[feats(Sv[te])].sum(1), 0, 1)
print(f"finetune {N} games eta {eta} epochs {ep} draw {d} from {[(os.path.relpath(f, L), round(sh, 3)) for f, sh in srcs]}: games used {len(games)}; "
      f"rmse against V* {np.sqrt(np.mean(er**2)):.4f}; bias {er.mean():+.3f}, on bad boards {er[lo].mean():+.3f}, others {er[~lo].mean():+.3f}; "
      f"mean move from the prior {np.mean(np.abs(pred - p0)):.4f}")
x.astype('<f8').tofile(out)
