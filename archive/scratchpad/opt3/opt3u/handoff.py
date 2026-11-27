# data agent 2026-11-27 17:15 (coordinator, option 3): the price of the uni6x-to-uni8q handoff with u8x's exact values. For each real
# arrival at 31744 (53,466 games of the base traces), the last decision before it (dec1, expectimax 2 plies to leaves at 31744 and up)
# and the one before (dec2, 3 plies): Q of each legal move from u8x's values (repr_lowent eval), the move played, and the set uni6x
# allowed (arr31744.txt: board, played, src, allowed mask, legal mask). Cost of the played move against the best move, in points of the
# 32768 per arrival, split into: the allowed set leaves the best move out (best of all - best in the set) and the choice inside the set
# (best in the set - played). u8x's exit values are fitted bands, not uni8q's zeros: this is a u8x read.
# args: ARR EVAL1 EVAL2 VALS [MAXMISS]
import numpy as np, sys, collections
arr, e1, e2, vals = sys.argv[1:5]; MM = float(sys.argv[5]) if len(sys.argv) > 5 else 0.01
V = {}
for l in open(vals):
    p = l.split()
    if len(p) >= 2 and p[1] != 'nan' and p[1] != 'NaN': V[int(p[0], 16)] = float(p[1])
def ev(f): return {l.split()[0]: [float(x) for x in l.split()[1:]] for l in open(f)}
E = [ev(e1), ev(e2)]
rows = [[], []]; cal = []
for l in open(arr):
    p = l.split(); g, won, entry = int(p[0]), int(p[1]), p[3]; v = V.get(int(entry, 16)); cal.append((won, v))
    for k in (0, 1):
        b, pl, src, adv, leg = p[4 + 5 * k], int(p[5 + 5 * k]), int(p[6 + 5 * k]), int(p[7 + 5 * k]), int(p[8 + 5 * k])
        q = E[k].get(b)
        if q is None: continue
        rows[k].append((g, won, v, pl, src, adv, leg, q[:4], q[4]))
c = [(w, v) for w, v in cal if v is not None]; w = np.array([x[0] for x in c]); v = np.array([x[1] for x in c])
print(f'{len(cal)} arrivals, {len(c)} with a u8x value: mean value {v.mean():.4f}, real {w.mean():.4f} +- {w.std() / np.sqrt(len(w)):.4f}')
for lo, hi in ((0, .5), (.5, .7), (.7, .8), (.8, .85), (.85, .9), (.9, 1.01)):
    m = (v >= lo) & (v < hi)
    if m.sum(): print(f'  value {lo:.2f}-{hi:.2f}: {int(m.sum())} ({100 * m.mean():.1f}%), value {v[m].mean():.3f}, real {w[m].mean():.3f} +- {w[m].std() / np.sqrt(m.sum()):.3f}')
se = lambda x: x.std(ddof=1) / np.sqrt(len(x)) if len(x) > 1 else float('nan')
for k, nm in ((0, 'last decision before the arrival (2 plies)'), (1, 'second to last decision (3 plies)')):
    R = rows[k]; print(f'== {nm}: {len(R)} decisions')
    src = collections.Counter(r[4] for r in R); print('  first advising table (0 sq8y, 1 uni8q, 2 st11k, 3 uni6x, 4 st13c, 5 st12i, 6 none):', dict(sorted(src.items())))
    out = []
    for g, won, v, pl, s, adv, leg, q, mm in R:
        legal = [d for d in range(4) if q[d] >= 0]
        if pl not in legal: continue
        ba = max(q[d] for d in legal); inset = [d for d in legal if (adv >> d) & 1]; bs = max(q[d] for d in inset) if inset else ba
        out.append((100 * (ba - q[pl]), 100 * (ba - bs), 100 * (bs - q[pl]), len(inset), mm, v if v is not None else -1, int(pl in inset or not inset), s, q[pl], len(legal)))
    A = np.array(out); ok = A[:, 4] <= MM
    print(f'  {len(A)} with a legal played move; missing mass (children under 31744 at the depth limit or outside the table) over {MM}: {int((~ok).sum())} ({100 * (~ok).mean():.2f}%), mean missing {A[:, 4].mean():.4f}; played move inside the allowed set {100 * A[:, 6].mean():.2f}%')
    print(f'  Q of the played move {A[ok, 8].mean():.4f}')
    def line(lab, m):
        x = A[m & ok]
        if len(x) < 20: return
        print(f'  {lab:34s}: n {len(x):6d} ({100 * len(x) / ok.sum():5.1f}%) | cost of the played move {x[:, 0].mean():.3f} +- {se(x[:, 0]):.3f} = set leaves the best out {x[:, 1].mean():.3f} +- {se(x[:, 1]):.3f} + choice in the set {x[:, 2].mean():.3f} +- {se(x[:, 2]):.3f} | cost over 0.5: {100 * (x[:, 0] > 0.5).mean():.1f}% | points per arrival {x[:, 0].sum() / ok.sum():.3f}')
    T = np.ones(len(A), bool); line('all', T)
    for n_, lab in ((0, 'no set (search plays)'), (1, 'set of 1 move (forced)'), (2, 'set of 2 moves'), (3, 'set of 3 moves')): line(lab, A[:, 3] == n_)
    line('1 legal move', A[:, 9] == 1); line('2+ legal moves, set of 1', (A[:, 9] > 1) & (A[:, 3] == 1))
    for lo, hi in ((-2, 0), (0, .5), (.5, .7), (.7, .8), (.8, .85), (.85, .9), (.9, 1.01)): line(f'arrival value {lo:.2f}-{hi:.2f}' if lo >= 0 else 'arrival has no value', (A[:, 5] >= lo) & (A[:, 5] < hi))
