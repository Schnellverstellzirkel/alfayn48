# classes.py DATA: Lean 9.95's class keys on uni8q's masks. Per class the best move order (fitted on even games) is played; exactness on odd
# games, for boards whose class was seen in the even games, and the share of odd boards with an unseen class.
import numpy as np, sys; sys.path.insert(0, sys.path[0]); import rl
D = rl.load(sys.argv[1]); H = D['g'] < (D['g'].max() + 1) // 2; D = {k: v[H] for k, v in D.items()}   # half the games (4 GB)
C = rl.cells(D['tb']).astype(np.int64); OK = rl.permok(D); tr = D['g'] % 2 == 0; te = ~tr
big = np.where(C >= 8, C, 0); small = np.where(C < 8, C, 0)
cnt = np.stack([(small == v).sum(1) for v in range(1, 8)], 1)   # counts of each free value
def h(M): M = np.ascontiguousarray(M.astype(np.int64)); return np.frombuffer(M.view(np.uint8).tobytes(), dtype=np.dtype((np.void, M.shape[1] * 8)))
keys = {
 'placement + counts of free values': np.hstack([big, cnt]),
 'placement + row 1 exact + counts below': np.hstack([big, C[:, 4:8], np.stack([(small[:, 8:] == v).sum(1) for v in range(1, 8)], 1)]),
 'placement + rows 1, 2 exact + counts in row 3': np.hstack([big, C[:, 4:12], np.stack([(small[:, 12:] == v).sum(1) for v in range(1, 8)], 1)]),
 'rows 2, 3 exact (cells 8-15) + placement': np.hstack([big, C[:, 8:]]),
 'whole board': C}
for nm, K in keys.items():
    u, inv = np.unique(h(K), return_inverse=True); nk = len(u)
    S = np.zeros((nk * 24,), np.int64); r0 = np.where(tr)[0]; o = OK[r0]; S += np.bincount((inv[r0][:, None] * 24 + np.arange(24))[o], minlength=nk * 24); S = S.reshape(nk, 24); seen = np.bincount(inv[tr], minlength=nk) > 0
    best = S.argmax(1); r = te & seen[inv]; ex = OK[r, best[inv[r]]].mean()
    # upper bound: best order per class fitted on all games (purity)
    S2 = np.bincount((inv[:, None] * 24 + np.arange(24))[OK], minlength=nk * 24).reshape(nk, 24); pur = S2.max(1).sum() / len(inv)
    print(f"{nm}: {nk} classes; odd boards in a seen class {100 * r.sum() / te.sum():.1f}%, exact there {100 * ex:.2f}%; purity (fit on all) {100 * pur:.2f}%")
