# networks agent 2026-11-26: isotonic map from network V(afterstate) to P(32768) by tile-sum band, fitted on live-conf outcomes
# (seeds 1 and 2 from empty), read on seed 3 (held out) and against uni6x_vals exact board values (a lower bound: exits worth 0)
import sys, numpy as np
C = sys.argv[1]; NETS = sys.argv[2].split(','); BANDS = [(30720 + 256 * k, 30720 + 256 * (k + 1)) for k in range(4)]
def ld(f, t): return np.fromfile(f'{C}/{f}', dtype=t)
def pav(y, w):
    v, ww, n = [], [], []
    for yi, wi in zip(y, w):
        v.append(yi); ww.append(wi); n.append(1)
        while len(v) > 1 and v[-2] >= v[-1]:
            a = (v[-2] * ww[-2] + v[-1] * ww[-1]) / (ww[-2] + ww[-1]); w2 = ww[-2] + ww[-1]; n2 = n[-2] + n[-1]
            v.pop(); ww.pop(); n.pop(); v[-1], ww[-1], n[-1] = a, w2, n2
    return np.repeat(v, n)
out = open(f'{C}/map.txt', 'w'); out.write('# net band_lo band_hi v_hi p: P(32768) = p of the first row with V <= v_hi (V above the last row: its p)\n')
for net in NETS:
    tr = [(ld(f'v{net}_{s}.bin', np.float32), ld(f'y{s}.bin', np.uint8), ld(f's{s}.bin', np.int32)) for s in (1, 2)]
    vt = np.concatenate([t[0] for t in tr]); yt = np.concatenate([t[1] for t in tr]).astype(float); st = np.concatenate([t[2] for t in tr])
    vh, yh, sh = ld(f'v{net}_3.bin', np.float32), ld('y3.bin', np.uint8).astype(float), ld('s3.bin', np.int32)
    vv, bv, ev, sv = ld(f'v{net}_v.bin', np.float32), ld('bv.bin', np.int32), ld('ev.bin', np.float64), ld('sv.bin', np.int32)
    print(f'== {net}: {len(vt)} training afterstates (seeds 1, 2), {len(vh)} held out (seed 3), {len(ev)} uni6x_vals boards')
    for lo, hi in BANDS:
        k = (st >= lo) & (st < hi); x, y = vt[k], yt[k]; o = np.argsort(x, kind='stable'); x, y = x[o], y[o]
        nb = min(2000, len(x) // 500); e = np.linspace(0, len(x), nb + 1).astype(int)
        bx = np.array([x[e[i + 1] - 1] for i in range(nb)]); by = np.array([y[e[i]:e[i + 1]].mean() for i in range(nb)]); bw = np.diff(e).astype(float)
        p = pav(by, bw)
        for i in range(nb):
            if i == nb - 1 or p[i + 1] != p[i]: out.write(f'{net} {lo} {hi} {bx[i]:.1f} {p[i]:.5f}\n')
        f = lambda v: p[np.minimum(np.searchsorted(bx, v), nb - 1)]
        kh = (sh >= lo) & (sh < hi); ph, yy = f(vh[kh]), yh[kh]; o = np.argsort(ph, kind='stable'); q = np.array_split(o, 20)
        ece = sum(abs(ph[i].mean() - yy[i].mean()) * len(i) for i in q) / len(ph); base = y.mean()
        bm, bc = np.mean((ph - yy) ** 2), np.mean((base - yy) ** 2)
        kv = (sv >= lo) & (sv < hi); line = ''
        if kv.any():
            pa = f(vv); pb = np.full(len(ev), -1.0); np.maximum.at(pb, bv, pa); d = pb[kv] - ev[kv]
            line = f' | uni6x_vals {kv.sum()} boards: mean exact {ev[kv].mean():.4f}, mean mapped {pb[kv].mean():.4f}, MAE {np.abs(d).mean():.4f}'
        print(f'  {lo}-{hi - 1}: train {k.sum()} (win {base:.4f}), held out {kh.sum()} (win {yy.mean():.4f}) | calibration error {ece:.4f} | Brier {bm:.4f} against {bc:.4f} for the constant | range of p {p[0]:.3f} to {p[-1]:.3f}{line}', flush=True)
print(f'map written: {C}/map.txt')
