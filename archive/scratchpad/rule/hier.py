# hier.py DATA MINSUP (techniques agent A, 2026-11-24, coordinator's hierarchy): the coarse key (placement, row 1 exact, counts below) picks a
# move order per class; inside each impure class with at least MINSUP even-game boards one split (feature, threshold, two move orders) on the
# relational and look-ahead features refines it, kept only when it gains on the even boards. Read on odd boards whose class was seen.
# Then the seen share of odd boards against the number of even games used, for the coarse and the fine key (the generalisation chart).
import numpy as np, sys; sys.path.insert(0, sys.path[0]); import rl
D = rl.load(sys.argv[1]); MS = int(sys.argv[2]); H = D['g'] < (D['g'].max() + 1) // 2; D = {k: v[H] for k, v in D.items()}
C = rl.cells(D['tb']).astype(np.int64); OK = rl.permok(D); tr = D['g'] % 2 == 0; te = ~tr; N = len(C)
F = rl.features(D); names = [k for k in F if not (k.startswith('c') and k[1:].isdigit())]; X = np.stack([F[k].astype(np.int16) for k in names], 1); del F
big = np.where(C >= 8, C, 0); small = np.where(C < 8, C, 0)
def h(M): M = np.ascontiguousarray(M.astype(np.int64)); return np.frombuffer(M.view(np.uint8).tobytes(), dtype=np.dtype((np.void, M.shape[1] * 8)))
coarse = np.hstack([big, C[:, 4:8], np.stack([(small[:, 8:] == v).sum(1) for v in range(1, 8)], 1)])
fine = np.hstack([big, C[:, 4:12], np.stack([(small[:, 12:] == v).sum(1) for v in range(1, 8)], 1)])
u, inv = np.unique(h(coarse), return_inverse=True); nk = len(u)
r0 = np.where(tr)[0]; S = np.bincount((inv[r0][:, None] * 24 + np.arange(24))[OK[r0]], minlength=nk * 24).reshape(nk, 24); ntr = np.bincount(inv[r0], minlength=nk)
best = S.argmax(1); imp = ntr - S.max(1)
pred = best[inv].copy(); order = np.argsort(inv[r0], kind='stable'); rs = r0[order]; starts = np.searchsorted(inv[rs], np.arange(nk)); ends = np.searchsorted(inv[rs], np.arange(nk), 'right')
split = {}   # class -> (feature, threshold, perm_le, perm_gt)
cand = np.where((ntr >= MS) & (imp > 0))[0]
for c in cand:
    rr = rs[starts[c]:ends[c]]; o = OK[rr]; e0 = imp[c]; bestg = (0, None)
    for fi in range(X.shape[1]):
        x = X[rr, fi]
        if x.min() == x.max(): continue
        for v in np.unique(x)[:-1]:
            le = x <= v; g = o[le].sum(0).max() + o[~le].sum(0).max() - (len(rr) - e0)
            if g > bestg[0]: bestg = (g, (fi, int(v), int(o[le].sum(0).argmax()), int(o[~le].sum(0).argmax())))
    if bestg[1] is not None and bestg[0] >= 2: split[c] = bestg[1]
for c, (fi, v, a, b) in split.items():
    rr = np.where(inv == c)[0]; pred[rr] = np.where(X[rr, fi] <= v, a, b)
seen = ntr[inv] > 0; rt = np.where(te & seen)[0]
e_coarse = OK[rt, best[inv[rt]]].mean(); e_h = OK[rt, pred[rt]].mean(); e_tr = OK[r0, pred[r0]].mean()
print(f"coarse key: {nk} classes ({(ntr > 0).sum()} seen in even games); impure with >= {MS} boards: {len(cand)}; splits kept: {len(split)}")
print(f"odd boards in a seen class {100 * len(rt) / te.sum():.1f}%: coarse alone {100 * e_coarse:.2f}% exact, coarse + one split per impure class {100 * e_h:.2f}% (even boards {100 * e_tr:.2f}%)")
print(f"stored: {(ntr > 0).sum()} class entries + {len(split)} splits, against {len(np.unique(h(fine)[tr]))} fine-key classes")
# generalisation chart: share of odd boards whose class was seen in the first k even games, and the class counts
G = D['g'].max() + 1; ev = np.unique(D['g'][tr])
for nm, K in (('coarse', coarse), ('fine', fine), ('whole board', C)):
    hk = h(K); line = []
    for frac in (1 / 16, 1 / 8, 1 / 4, 1 / 2, 1):
        k = ev[int(len(ev) * frac) - 1]; sel = tr & (D['g'] <= k); sk = np.unique(hk[sel]); line.append(f"{int(len(ev) * frac)} games: {len(sk)} classes, seen {100 * np.isin(hk[te], sk).mean():.1f}%")
    print(f"{nm}: " + " | ".join(line))
# bits, Lean's way (coordinator): classes + splits + exceptions, the exceptions = distinct even-game boards where coarse + split errs.
# A class entry = its key (a 64-bit hash) and a move order (5 bits); a split = class id, feature, threshold, two orders (48 bits); an exception
# = the board (64 bits) and its move (2 bits). Against uni8q's files (21 GB, 0.48 bits a state over all its states).
bad = OK[r0, pred[r0]] == 0; exb = np.unique(D['tb'][r0][bad]); nseen = int((ntr > 0).sum()); bits = nseen * 69 + len(split) * 48 + len(exb) * 66
ub = np.unique(D['tb'][r0])
print(f"bits: {nseen} classes x 69 + {len(split)} splits x 48 + {len(exb)} exception boards x 66 = {bits / 8e6:.2f} MB, for {len(ub)} distinct reached boards ({bits / len(ub):.1f} bits a reached board); uni8q's files 21 GB")
p = 1 - OK[rt, pred[rt]].mean(); print(f"on new games: exact {100 * (1 - p) * len(rt) / te.sum():.1f}% of odd boards from the stored rule (seen classes); the other {100 * (1 - len(rt) / te.sum()):.1f}% fall in unseen classes")
