#!/usr/bin/env python3
"""STRATEGY round 2 ideas 3, 5 and 10 on existing paired logs (scheduling agent, 2026-11-23).
3: anytime-valid confidence sequence (normal mixture, Robbins) on the paired luck-adjusted differences, chunk by chunk.
5: CUPED on the paired difference with covariates both arms share (A's luck bands under the gate).
10: surrogate endpoint: the arm effect on 'final tile sum >= S' against the effect on the win."""
import numpy as np, sys
H = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/'; T = '/mnt/steamlibrary/g2048math/traces/'
NB = 33
def load(fs): return np.concatenate([np.loadtxt(f, ndmin=2) for f in fs])
def adj(Z, X, K=8, lam=1e-2):
    n = len(Z); X = X[:, X.std(0) > 0]; idx = np.arange(n) % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k; sd = X[tr].std(0); sd = np.where(sd > 0, sd, 1.0)
        A = (X[tr] - X[tr].mean(0)) / sd; b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - (X[te] / sd) @ b
    return Y
def bands(D): m = lambda X: np.stack([X[:, j:j + 2].sum(1) for j in range(0, X.shape[1], 2)], 1); return m(D[:, 4:4 + NB])
def cs_stop(d, chunk=500, alpha=0.05, n0=2000, width=None):
    """first chunk at which the normal-mixture confidence sequence excludes 0 (or its half-width is under `width`)"""
    s2 = d.var(); rho = n0 * s2
    for n in range(chunk, len(d) + 1, chunk):
        S = d[:n].sum(); v = n * s2 + rho; half = np.sqrt(v * np.log(v / (rho * alpha ** 2))) / n
        if abs(S / n) > half: return n, 'sign', 100 * S / n, 100 * half
        if width and 100 * half < width: return n, 'width', 100 * S / n, 100 * half
    return None, 'none', 100 * d.mean(), 100 * half
def study(name, fa, fb, gate_band):
    A, B = load(fa), load(fb); n = min(len(A), len(B)); A, B = A[:n], B[:n]
    YA, YB = adj(A[:, 0], bands(A)), adj(B[:, 0], bands(B)); d = YB - YA; dz = B[:, 0] - A[:, 0]
    se = lambda v: 100 * v.std(ddof=1) / np.sqrt(len(v))
    print(f"== {name}: {n} pairs | luck-adjusted {100*d.mean():+.2f} +- {se(d):.2f} | plain {100*dz.mean():+.2f} +- {se(dz):.2f}")
    # 3
    for w in (None, 0.6, 0.4):
        st = cs_stop(d, width=w); print(f"  idea 3, confidence sequence (alpha 0.05{', or half-width under %.1f' % w if w else ''}): stops at {st[0]} pairs ({st[1]}), estimate {st[2]:+.2f}, half-width {st[3]:.2f}; fixed run {n}")
    # 5: covariates both arms share: A's luck bands under the gate (the same numbers as B's when B plays as A there)
    if gate_band:
        X = A[:, 4:4 + gate_band]; sh = np.abs(A[:, 4:4 + gate_band] - B[:, 4:4 + gate_band]).max()
        d5 = adj(d, X); d5z = adj(dz, X)
        print(f"  idea 5, CUPED with A's {gate_band} luck bands under the gate (largest A-B difference in them {sh:.2e}): luck-adjusted +- {se(d):.3f} -> {se(d5):.3f}, plain +- {se(dz):.3f} -> {se(d5z):.3f}")
    # 10: surrogate endpoints
    for S in (24576, 28672, 31744):
        sa, sb = (A[:, -1] >= S).astype(float), (B[:, -1] >= S).astype(float); ds = sb - sa
        print(f"  idea 10, surrogate 'tile sum reached {S}': effect {100*ds.mean():+.2f} +- {se(ds):.2f} (A {100*sa.mean():.1f}%), against the win {100*dz.mean():+.2f}")
    return d
g = sorted(f.split('_')[-1][:-4] for f in __import__('glob').glob(H + 'pre_*.out'))
g = [s for s in g if sum(1 for _ in open(H + f'pre_{s}.out')) == 500 and __import__('os').path.exists(H + f'g1h_{s}.out') and sum(1 for _ in open(H + f'g1h_{s}.out')) == 500]
study(f"g1h against pre from empty, seeds {g[0]} to {g[-1]}", [H + f'pre_{s}.out' for s in g], [H + f'g1h_{s}.out' for s in g], 31)
s34 = [s for s in range(30001, 30018) if __import__('os').path.exists(T + f'r3_s{s}.out')]
study(f"rung 4 against rung 3, seeds {s34[0]} to {s34[-1]}", [T + f'r3_s{s}.out' for s in s34], [T + f'r4_s{s}.out' for s in s34], 0)
