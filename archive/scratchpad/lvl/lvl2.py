# networks agent 2026-11-26 18:20: R = A_exit / A_inlist. The live player never plays a list exit (no played class-1 record in the 12,000
# base games), so A_exit comes from the exit pools: V and W are independent live games from the same exit board, and a 32768 win needs the
# stage tile, so E[W] = P(stage) x A(after the stage). Per band: A_exit = sum W / sum V over the exits with W played (ratio estimator,
# delta-method se). A_inlist = the W of base games that reached the table's terminal in the list and then made the stage tile (lvl.py rows).
# Visit weights: class-1 records (exit afterstates available on advised boards) a band in the 12,000 base games.
import sys, numpy as np
C = '/mnt/steamlibrary/g2048math/u6log/cal'; S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
a = np.load(f'{S}/exv/exits.npy'); rows = [l.split() for l in open(f'{S}/lvl/rows.txt')]
NAMES = ['st11k', 'st12i', 'st13c']; LO = [28928, 26880, 23552]
for ti, nm in enumerate(NAMES):
    r = np.fromfile(f'{C}/x19x_{nm}.rec', dtype=dt); s1 = r['s'][r['c'] == 1].astype(np.int64); vis = np.bincount((s1 - LO[ti]) // 256, minlength=8)
    I = [x for x in rows if x[0] == nm and x[2] == '1']; Ai = np.mean([int(x[5]) for x in I]); sAi = np.sqrt(Ai * (1 - Ai) / len(I))
    m = (a['t'] == ti) & (a['w'] != 255); W = a['w'][m].astype(float); V = (a['v'][m] >= 1).astype(float); H = (a['v'][m] == 1).astype(float); Aw = (a['v'][m] == 2).astype(float)
    b = (a['s'][m].astype(np.int64) - LO[ti]) // 256
    print(f'{nm}: in list A {Ai:.3f} +- {sAi:.3f} ({len(I)} games) | exits with W {m.sum()}, W {W.mean():.3f}, V {V.mean():.3f}')
    ws = wr = 0; out = []
    for bb in range(8):
        k = b == bb; n = k.sum()
        if n < 20: continue
        mw, mv = W[k].mean(), V[k].mean(); A = mw / mv; cov = np.cov(W[k], V[k]); se = A * np.sqrt(cov[0, 0] / mw ** 2 + cov[1, 1] / mv ** 2 - 2 * cov[0, 1] / (mw * mv)) / np.sqrt(n)
        R = A / Ai; sR = R * np.sqrt((se / A) ** 2 + (sAi / Ai) ** 2); out.append((bb, R, sR)); ws += vis[bb]; wr += vis[bb] * R
        print(f'   exit band {LO[ti] + 256 * bb:5d}+: {n:4d} exits, W {mw:.3f}, V {mv:.3f}, A_exit {A:.3f} +- {se:.3f} | R {R:.3f} +- {sR:.3f} | exit visits {vis[bb]}')
    mw, mv = W.mean(), V.mean(); A = mw / mv; cov = np.cov(W, V); se = A * np.sqrt(cov[0, 0] / mw ** 2 + cov[1, 1] / mv ** 2 - 2 * cov[0, 1] / (mw * mv)) / np.sqrt(len(W))
    print(f'   all: A_exit {A:.3f} +- {se:.3f}, R {A / Ai:.3f} | visit-weighted mean of band R {wr / max(ws, 1):.3f}')
    if nm == 'st11k':   # home and away: sum W = A_h sum home + A_a sum away over bands (least squares on band sums)
        X = np.array([[H[b == bb].sum(), Aw[b == bb].sum()] for bb in range(8) if (b == bb).sum() >= 20]); y = np.array([W[b == bb].sum() for bb in range(8) if (b == bb).sum() >= 20])
        sol, *_ = np.linalg.lstsq(X, y, rcond=None); res = y - X @ sol; cv = np.linalg.inv(X.T @ X) * (res @ res) / max(len(y) - 2, 1)
        Ih = [x for x in I if x[4] == '1']; Ah = np.mean([int(x[5]) for x in Ih])
        print(f'   st11k home/away from band sums: A_home {sol[0]:.3f} +- {np.sqrt(cv[0, 0]):.3f}, A_away {sol[1]:.3f} +- {np.sqrt(cv[1, 1]):.3f} | in list (home stage tile {len(Ih)} games) A {Ah:.3f} | R_home {sol[0] / Ai:.3f}, R_away {sol[1] / Ai:.3f}; the table weighs away 0.5 of home')
