# pst.py DATA EPOCHS [ROWPAIR]: a piece-square value of the afterstate (one weight per cell and tile value, 256 weights, plus one per
# empty count) ranks the legal moves; the move of the highest value is played. Fitted by softmax on the mask (the likelihood of the
# table's moves), train on even games, test on odd. With ROWPAIR=1 the weights are per (pair of adjacent cells, two values) instead.
import numpy as np, sys; sys.path.insert(0, sys.path[0]); import rl
D = rl.load(sys.argv[1]); EP = int(sys.argv[2]); PAIR = len(sys.argv) > 3 and sys.argv[3] == '1'
C = rl.cells(D['tb']); N = len(C); m = D['m']; l = D['l']
A = np.stack([rl.move(C, nm)[0] for nm in 'LRUD'], 1)   # (N, 4, 16)
if PAIR:
    prs = [(r*4+c, r*4+c+1) for r in range(4) for c in range(3)] + [(r*4+c, r*4+c+4) for r in range(3) for c in range(4)]
    idx = np.stack([k * 256 + A[:, :, a].astype(np.int64) * 16 + A[:, :, b] for k, (a, b) in enumerate(prs)], 2).astype(np.int32); NW = len(prs) * 256
else:
    idx = np.stack([i * 16 + A[:, :, i].astype(np.int64) for i in range(16)], 2).astype(np.int32); NW = 256
emp = (A == 0).sum(2); idx = np.concatenate([idx, (NW + emp)[:, :, None]], 2); NW += 17
leg = np.stack([(l >> d) & 1 == 1 for d in range(4)], 1); msk = np.stack([(m >> d) & 1 == 1 for d in range(4)], 1)
tr = D['g'] % 2 == 0; te = ~tr; W = np.zeros(NW); lr = float(__import__("os").environ.get("LR", "4"))
def score(rows): s = W[idx[rows]].sum(2); return np.where(leg[rows], s, -1e9)
def acc(rows): s = score(rows); return msk[rows][np.arange(rows.sum() if rows.dtype == bool else len(rows)), s.argmax(1)].mean()
rt = np.where(tr)[0]; rng = np.random.default_rng(1)
for ep in range(EP):
    rng.shuffle(rt)
    for b0 in range(0, len(rt), 20000):
        r = rt[b0:b0 + 20000]; s = score(r); s -= s.max(1, keepdims=True); p = np.exp(s); p /= p.sum(1, keepdims=True)
        pm = (p * msk[r]).sum(1, keepdims=True); q = p * msk[r] / pm   # gradient of log P(mask): q - p
        g = (q - p)[:, :, None] * np.ones(idx.shape[2])[None, None, :]
        W += lr * np.bincount(idx[r].ravel(), weights=g.ravel(), minlength=NW) / len(r)
    print(f"epoch {ep + 1}: train exact {100 * acc(np.where(tr)[0]):.3f}%, test exact {100 * acc(np.where(te)[0]):.3f}%", flush=True)
np.save(sys.argv[1] + ('.pair' if PAIR else '.pst') + '.npy', W)
