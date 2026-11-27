# techniques agent D: build-step features against the rung-3 search value (sc3_out.txt), outcome = death in the step (and game lost)
import sys, numpy as np
P = sys.path[0]
L = dict(np.load(P + '/steps.npz')); cor = np.load(P + '/cor16.npy')
R = []; V = []; T = []
SF = sys.argv[1] if len(sys.argv) > 1 else P + '/sc3_out.txt'
for ln in open(SF):
    a, b = ln.split('|'); w = a.split(); sc = [float(x) for x in b.split() if x != 'nan']
    R.append(int(w[0])); T.append(w[1].split(',')); V.append(max(sc) if sc else 0.0)
R = np.array(R); V = np.array(V)
def logit(X, y, it=30):
    X = np.column_stack(X); b = np.zeros(X.shape[1])
    for _ in range(it):
        p = 1 / (1 + np.exp(-np.clip(X @ b, -30, 30))); W = p * (1 - p) + 1e-9
        H = X.T @ (X * W[:, None]) + 1e-6 * np.eye(X.shape[1]); b = b + np.linalg.solve(H, X.T @ (y - p))
    p = 1 / (1 + np.exp(-np.clip(X @ b, -30, 30))); H = X.T @ (X * (p * (1 - p))[:, None]) + 1e-6 * np.eye(X.shape[1])
    se = np.sqrt(np.diag(np.linalg.inv(H))); ll = np.sum(y * np.log(p + 1e-12) + (1 - y) * np.log(1 - p + 1e-12))
    return b, se, ll
def auc(x, y):
    o = np.argsort(x, kind='stable'); r = np.empty(len(x)); r[o] = np.arange(len(x)) + 1
    n1 = y.sum(); n0 = len(y) - n1; return (r[y].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
feats = {
    'empty cells': lambda r: L['emp'][r], 'tiles in rows 3-4': lambda r: L['r23n'][r], 'largest exp in rows 3-4': lambda r: L['r23max'][r],
    'tiles >=64 in rows 3-4': lambda r: L['r23ge64'][r], 'row 2 full': lambda r: L['r2full'][r], 'stranded tiles': lambda r: L['strand'][r],
    'stranded in rows 1-2': lambda r: L['strand01'][r], 'feeder length': lambda r: L['flen'][r], 'feeder sum': lambda r: L['fsum'][r],
    'build cell holds the largest loose': lambda r: (L['bcell'][r] == 1).astype(int), 'build cell holds a smaller tile': lambda r: (L['bcell'][r] == 2).astype(int),
    'excess tiles': lambda r: L['excess'][r], 'legal moves': lambda r: L['legal'][r], 'chain-keeping moves': lambda r: L['keep'][r],
    '16384 off its corner': lambda r: (~cor[r]).astype(int), 'chain out of place': lambda r: 1 - L['inform'][r], 'largest loose exp': lambda r: L['L1'][r],
    'loose tiles': lambda r: L['nloose'][r]}
for s, nm in ((0, '2048 build'), (1, '1024 build')):
    tags = sorted({x for t in T for x in t}, key=lambda q: (q[0], int(q[1:]) if q[1:].isdigit() else 0))
    for tag in tags:
        sel = np.array([(L['step'][r] == s) and (tag in t) for r, t in zip(R, T)]); r = R[sel]; v = V[sel]
        if len(r) == 0: continue
        for yname, y in (('death in the step', L['died'][r].astype(bool)), ('game lost', ~L['won'][r].astype(bool))):
            if y.sum() < 5: continue
            vz = (v - v.mean()) / (v.std() + 1e-9)
            vr = np.argsort(np.argsort(v)) / len(v)
            # value control: z-score and its square, plus the rank (flexible)
            sz = (L['sum'][r] - L['sum'][r].mean()) / (L['sum'][r].std() + 1e-9)
            base = [np.ones(len(r)), vz, vz ** 2, vr, sz]
            b0, se0, ll0 = logit(base, y.astype(float))
            print(f"\n{nm}, checkpoint {tag}: {len(r)} boards, {yname} {y.sum()} ({100*y.mean():.1f}%), AUC of the search value {1-auc(v, y):.3f}")
            out = []
            for fn, f in feats.items():
                x = f(r).astype(float)
                if x.std() == 0: continue
                xz = (x - x.mean()) / x.std()
                b, se, ll = logit(base + [xz], y.astype(float))
                bp, sep, _ = logit([np.ones(len(r)), xz], y.astype(float))
                out.append((abs(b[-1] / se[-1]), fn, bp[-1], sep[-1], b[-1], se[-1], 2 * (ll - ll0), x.mean(), x[y].mean(), x[~y].mean()))
            out.sort(reverse=True)
            for o in out[:int(sys.argv[2]) if len(sys.argv) > 2 else 8]:
                print(f"   {o[1]:>36}: mean {o[8]:6.2f} (bad) against {o[9]:6.2f} | plain coef {o[2]:+.2f} +- {o[3]:.2f} | at equal value {o[4]:+.2f} +- {o[5]:.2f} (LR {o[6]:5.1f})")
