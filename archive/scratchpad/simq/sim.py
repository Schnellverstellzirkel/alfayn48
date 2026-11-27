import numpy as np, time
rng = np.random.default_rng(1)
L, W, A, K = 5000, 256, 4, 13
k = rng.integers(1, K + 1, size=(W, A))
w = (np.arange(K)[None, None, :] < k[:, :, None]) / k[:, :, None]
i1 = rng.integers(0, W, size=(W, A, K)); i2 = rng.integers(0, W, size=(W, A, K))
modes = [("f64", 0, "ref"), ("f32", 0, "f32")]
for b in (8, 12, 16, 20, 24):
    for kind in ("down", "near", "stoch"):
        modes.append((f"{kind}{b}", b, kind))
M = len(modes)
Vq1 = np.ones((M, W)); Vq2 = np.ones((M, W)); Vp1 = np.ones((M, W)); Vp2 = np.ones((M, W))
t = time.time()
for l in range(L):
    d = rng.exponential(6e-4, size=(W, A))
    Q = (1 - d)[None] * (0.9 * (Vq1[:, i1] * w).sum(-1) + 0.1 * (Vq2[:, i2] * w).sum(-1))
    a = Q.argmax(-1); v = Q.max(-1)
    P = (1 - d)[None] * (0.9 * (Vp1[:, i1] * w).sum(-1) + 0.1 * (Vp2[:, i2] * w).sum(-1))
    vp = np.take_along_axis(P, a[..., None], -1)[..., 0]
    nv = np.empty_like(v)
    for m, (name, b, kind) in enumerate(modes):
        if kind == "ref": nv[m] = v[m]
        elif kind == "f32": nv[m] = v[m].astype(np.float32)
        else:
            S = 2.0 ** b - 1
            x = v[m] * S
            if kind == "down": y = np.floor(x)
            elif kind == "near": y = np.rint(x)
            else: y = np.floor(x + rng.random(W))
            nv[m] = y / S
    Vq2, Vq1 = Vq1, nv; Vp2, Vp1 = Vp1, vp
ref = Vq1[0]
print("layers", L, "width", W, "time %.0fs" % (time.time() - t), "V* mean %.4f min %.4f max %.4f" % (ref.mean(), ref.min(), ref.max()))
print("%-8s %10s %11s %10s %11s %10s %10s" % ("mode", "q", "mean err", "max|err|", "mean loss", "max loss", "L*q"))
for m, (name, b, kind) in enumerate(modes):
    q = 1 / (2.0 ** b - 1) if b else 0
    e = Vq1[m] - ref; loss = ref - Vp1[m]
    print("%-8s %10.2e %+11.2e %10.2e %+11.2e %10.2e %10.2e" % (name, q, e.mean(), np.abs(e).max(), loss.mean(), loss.max(), L * q))
