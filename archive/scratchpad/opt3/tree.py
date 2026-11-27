# data agent 2026-11-24, round 4 idea 2 (ID3 on the table): a decision tree that names one move, fitted on uni8q's
# advised states (dump of repr_rule), misses counted on held-out layers (a miss = the tree's move is not in the mask).
# Usage: tree.py DUMP [LEAVES,...]   train = layers h % 20 == 0, test = layers h % 20 == 10 (HSTEP 10 dump)
import sys, numpy as np, heapq
raw = np.fromfile(sys.argv[1], dtype=np.uint8).reshape(-1, 16)
bd = raw[:, :8].copy().view('<u8').ravel(); m = raw[:, 8]; legal = raw[:, 9]; fam = raw[:, 10]
h = raw[:, 12:14].copy().view('<u2').ravel(); e = raw[:, 14:16].copy().view('<u2').ravel()
cells = ((bd[:, None] >> (np.arange(16, dtype=np.uint64) * np.uint64(4))) & np.uint64(15)).astype(np.int64)
emp = np.stack([(e >> (4 * d)) & 15 for d in range(4)], 1).astype(np.int64)
leg = np.stack([(legal >> d) & 1 for d in range(4)], 1).astype(np.int64)
nemp = (cells == 0).sum(1)
mx = np.where(leg == 1, emp, -1).max(1)
best = np.stack([(np.where(leg[:, d] == 1, emp[:, d], -1) == mx) for d in range(4)], 1).astype(np.int64)  # move keeps the most empties
X = np.concatenate([cells, emp, leg, best, nemp[:, None], fam[:, None].astype(np.int64), np.minimum(h, 255)[:, None].astype(np.int64) // 16], 1).astype(np.int32)
names = ['c%d' % i for i in range(16)] + ['emp' + x for x in 'LRUD'] + ['leg' + x for x in 'LRUD'] + ['best' + x for x in 'LRUD'] + ['nemp', 'fam', 'h16']
M = np.stack([(m >> d) & 1 for d in range(4)], 1).astype(np.int64)      # membership of each move in the mask
order = [2, 0, 1, 3]                                                      # U L R D (the best fixed order on this table)
y = np.full(len(m), -1)
for d in reversed(order): y = np.where(M[:, d] == 1, d, y)                # label: first move of the mask in that order
tr = (h % 20 == 0); te = (h % 20 == 10)
print('samples %d, train %d, test %d, single-move masks %.2f%%' % (len(m), tr.sum(), te.sum(), 100 * (M.sum(1) == 1).mean()))
V = X.max(0) + 1
def stats(idx): return np.bincount(y[idx], minlength=4), M[idx].sum(0)
def gini(c): n = c.sum(); return 0.0 if n == 0 else n - (c * c).sum() / n
def best_split(idx):
    yi = y[idx]; base = gini(np.bincount(yi, minlength=4)); bestg = (0.0, None)
    for f in range(X.shape[1]):
        x = X[idx, f]; nv = V[f]; tab = np.bincount(x * 4 + yi, minlength=nv * 4).reshape(nv, 4).astype(np.float64)
        cum = np.cumsum(tab, 0); tot = cum[-1]
        for t in range(nv - 1):   # x <= t
            L = cum[t]; R = tot - L
            if L.sum() < 50 or R.sum() < 50: continue
            g = base - gini(L) - gini(R)
            if g > bestg[0]: bestg = (g, (f, t, 0))
        if nv <= 16:
            for t in range(nv):   # x == t
                L = tab[t]; R = tot - L
                if L.sum() < 50 or R.sum() < 50: continue
                g = base - gini(L) - gini(R)
                if g > bestg[0]: bestg = (g, (f, t, 1))
    return bestg
def go(f, t, k, idx): x = X[idx, f]; return (x == t) if k else (x <= t)
budgets = [int(v) for v in (sys.argv[2] if len(sys.argv) > 2 else '1,16,64,256,1024,4096').split(',')]
heap = []; cnt = 0
def push(tri, tei):
    global cnt; g, sp = best_split(tri) if len(tri) >= 100 else (0.0, None); heapq.heappush(heap, (-g, cnt, tri, tei, sp)); cnt += 1
push(np.nonzero(tr)[0], np.nonzero(te)[0]); final = []
def report(nl):
    mtr = mte = 0
    for x in [(h_[2], h_[3]) for h_ in heap] + final:
        tri, tei = x; pred = int(np.argmax(M[tri].sum(0))); mtr += len(tri) - M[tri, pred].sum(); mte += len(tei) - M[tei, pred].sum()
    print('leaves %5d: train misses %.3f%%, held-out misses %.3f%%, about %d bytes' % (nl, 100 * mtr / tr.sum(), 100 * mte / te.sum(), 8 * nl)); sys.stdout.flush()
first = True
while heap:
    nl = len(heap) + len(final)
    if nl in budgets: report(nl); budgets = [b for b in budgets if b != nl]
    if not budgets: break
    ng, _, tri, tei, sp = heapq.heappop(heap)
    if sp is None or -ng <= 1e-9: final.append((tri, tei)); continue
    f, t, k = sp; g1 = go(f, t, k, tri); g2 = go(f, t, k, tei)
    if first: print('root split: %s %s %d' % (names[f], '==' if k else '<=', t)); first = False
    push(tri[g1], tei[g2]); push(tri[~g1], tei[~g2])
if budgets: report(len(heap) + len(final))
