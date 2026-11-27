# feat.py (Lean 2026-11-27, coordinator 01:35): within-band spread of exit outcomes. Linear probability model of the outcome on four cheap
# features of the exit afterstate, with the tile sum held inside the band (a dummy per band plus the offset in the band):
#   empty (empty cells), maxhome (the largest tile in a corner), breaks (rows and columns whose nonzero tiles are not monotone), surv1.
# HC1 robust standard errors. A feature carries real spread if |t| > 3 and its per-sd effect is a few points or more.
# CLI: feat.py NAME BANDS POOL... (POOL prefix with .bin.y and .v, or .out whose first field is the outcome); outcome = success (code > 0).
import sys, numpy as np
def feats(y):
    nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], 1).astype(np.int64); g = nib.reshape(-1, 4, 4)
    empty = (nib == 0).sum(1); mx = nib.max(1); maxhome = (g[:, [0, 0, 3, 3], [0, 3, 0, 3]] == mx[:, None]).any(1).astype(float)
    def nonmono(lines):  # lines: (n, 8, 4)
        out = np.zeros(len(lines), int)
        for k in range(lines.shape[1]):
            for i in range(len(lines)):
                v = [t for t in lines[i, k] if t]; d = np.diff(v)
                out[i] += bool(len(v) > 2 and (d > 0).any() and (d < 0).any())
        return out
    breaks = nonmono(np.concatenate([g, g.transpose(0, 2, 1)], 1))
    sv = np.ones(len(y))
    for i in np.flatnonzero(empty == 1):
        c = nib[i].copy(); e = int(np.flatnonzero(c == 0)[0]); s = 0.0
        for t, p in ((1, 0.9), (2, 0.1)):
            c[e] = t; b = c.reshape(4, 4); s += p * bool((b[:, 1:] == b[:, :-1]).any() or (b[1:] == b[:-1]).any())
        sv[i] = s
    ts = np.where(nib > 0, 1 << nib, 0).sum(1)
    return ts, {"empty": empty.astype(float), "maxhome": maxhome, "breaks": breaks.astype(float), "surv1": sv}
def analyze(y, out, edges, label="success"):
    ts, F = feats(y); band = np.searchsorted(np.array(edges[1:]), ts, side="right"); ok = (ts >= edges[0]) & (band < len(edges) - 1)
    y_, b_, ts_ = out[ok].astype(float), band[ok], ts[ok]; nb = len(edges) - 1
    D = np.zeros((len(y_), nb)); D[np.arange(len(y_)), b_] = 1; lo = np.array(edges[:-1])[b_]; wid = (np.array(edges[1:]) - np.array(edges[:-1]))[b_]
    names = list(F); Z = np.stack([F[k][ok] for k in names], 1); X = np.concatenate([D[:, D.sum(0) > 0], ((ts_ - lo) / wid)[:, None], Z], 1)
    beta, *_ = np.linalg.lstsq(X, y_, rcond=None); r = y_ - X @ beta; XtXi = np.linalg.pinv(X.T @ X); n, k = X.shape
    V = XtXi @ (X.T * r ** 2) @ X @ XtXi * n / (n - k); se = np.sqrt(np.diag(V)); j0 = X.shape[1] - len(names)
    wsd = np.sqrt(np.mean((y_ - (D @ (np.linalg.pinv(D) @ y_))) ** 2)); fz = Z @ beta[j0:]; fsd = np.sqrt(np.mean((fz - D @ (np.linalg.pinv(D) @ fz)) ** 2))
    print(f"  within-band model of {label} on {n} exits in {int((D.sum(0) > 0).sum())} bands: outcome sd inside bands {wsd:.3f}, feature part sd inside bands {fsd:.3f}")
    print(f"  {'offset in band':14s} coef {beta[j0 - 1]:+.4f} se {se[j0 - 1]:.4f}")
    for j, nm in enumerate(names):
        zs = Z[:, j].std(); print(f"  {nm:14s} coef {beta[j0 + j]:+.4f} se {se[j0 + j]:.4f} t {beta[j0 + j] / se[j0 + j]:+.1f}, mean {Z[:, j].mean():.3f} sd {zs:.3f}, per-sd effect {beta[j0 + j] * zs:+.4f}")
    return beta[j0:], se[j0:]
if __name__ == "__main__":
    name, bf, pools = sys.argv[1], sys.argv[2], sys.argv[3:]; ys, vs = [], []
    for p in pools:
        y = np.fromfile(p + '.bin.y', '<u8')
        try: v = np.fromfile(p + '.v', 'u1').astype(int)
        except FileNotFoundError: v = np.array([int(l.split()[0]) for l in open(p + '.out')])
        assert len(y) == len(v), p; ys.append(y); vs.append(v)
    y = np.concatenate(ys); v = np.concatenate(vs); B = [tuple(map(int, l.split()[:2])) for l in open(bf) if l.strip() and not l.startswith('#')]
    edges = [B[0][0]] + [hi + 1 for lo, hi in B]; print(f"{name}: {len(y)} pool exits, bands {B[0][0]} to {B[-1][1]}")
    analyze(y, (v > 0).astype(int), edges, "success (not a death)")
