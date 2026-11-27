# networks agent 2026-11-26: the map of map.txt on exit afterstates and on off-list boards (largest mapped value over the legal moves)
import sys, numpy as np
C = sys.argv[1]; rows = [l.split() for l in open(f'{C}/map.txt') if not l.startswith('#')]
def tsum(x):
    s = np.zeros(len(x), np.int64)
    for i in range(16):
        e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, np.left_shift(1, e), 0)
    return s
def apply(net, v, s):
    p = np.full(len(v), np.nan)
    for lo in sorted({int(r[1]) for r in rows if r[0] == net}):
        rr = [r for r in rows if r[0] == net and int(r[1]) == lo]; hi = int(rr[0][2]); vh = np.array([float(r[3]) for r in rr]); pp = np.array([float(r[4]) for r in rr])
        k = (s >= lo) & (s < hi); p[k] = pp[np.minimum(np.searchsorted(vh, v[k]), len(pp) - 1)]
    return p
xe, ye = np.fromfile(f'{C}/xe.bin', np.uint64), np.fromfile(f'{C}/ye.bin', np.uint8).astype(float)
xo, bo, yo = np.fromfile(f'{C}/xo.bin', np.uint64), np.fromfile(f'{C}/bo.bin', np.int32), np.fromfile(f'{C}/yo.bin', np.uint8).astype(float)
for net in sys.argv[2].split(','):
    pe = apply(net, np.fromfile(f'{C}/v{net}_e.bin', np.float32), tsum(xe)); k = ~np.isnan(pe)
    se = (ye[k].mean() * (1 - ye[k].mean()) / k.sum()) ** 0.5
    print(f'{net} exits: {k.sum()} afterstates | mapped mean {pe[k].mean():.3f} | observed win {ye[k].mean():.3f} +- {se:.3f} | mean abs error per event {np.abs(pe[k] - ye[k]).mean():.3f}')
    pa = apply(net, np.fromfile(f'{C}/v{net}_o.bin', np.float32), tsum(xo)); pb = np.full(len(yo), -1.0); np.maximum.at(pb, bo, np.nan_to_num(pa, nan=-1.0)); k = pb >= 0
    o = np.argsort(pb[k]); q = np.array_split(o, 10); p, y = pb[k], yo[k]
    print(f'{net} off-list boards: {k.sum()} visits | mapped mean {p.mean():.3f} | observed win per visit {y.mean():.3f} | calibration error over 10 bins {sum(abs(p[i].mean() - y[i].mean()) * len(i) for i in q) / len(p):.3f}')
    print('   by bin (mapped, observed): ' + ' '.join(f'{p[i].mean():.2f}/{y[i].mean():.2f}' for i in q))
