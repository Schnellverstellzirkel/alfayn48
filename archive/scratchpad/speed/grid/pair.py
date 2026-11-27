# pair.py DIR_A DIR_B [..]: the chain estimate of each arm per start board and the paired differences against the first arm
import sys, os, glob, numpy as np
def chain(d):
    ks = sorted(int(os.path.basename(f)[5:-5]) for f in glob.glob(d + '/stage*.list')); lists = [f"{d}/stage{k}.list" for k in ks]
    Zs = [np.loadtxt(f, ndmin=2)[:, 0] for f in lists]; val = Zs[-1].astype(float)
    for k in range(len(lists) - 1, 0, -1):
        na = int(Zs[k - 1].sum()); M = len(val) // max(na, 1) if na else 1; assert na == 0 or len(val) == na * M, (d, k, len(val), na)
        up = np.zeros(len(Zs[k - 1])); idx = np.flatnonzero(Zs[k - 1] > 0)
        if na: up[idx] = val.reshape(na, M).mean(1)
        val = up
    cpu = float(open(d + '/total.cpu').read()) if os.path.exists(d + '/total.cpu') else float('nan')
    return val, cpu
def chains(arg):   # an arm may be several directories (seeds) joined by commas: the start boards follow each other
    vs, cs = zip(*[chain(d) for d in arg.split(',')]); return np.concatenate(vs), sum(cs)
base, bc = chains(sys.argv[1]); n = len(base)
print(f"{'arm':28s} {'share':>7s} {'+-':>5s} {'CPU s':>8s} {'cost':>5s} {'against the first':>18s} {'+-':>5s}")
for d in sys.argv[1:]:
    v, c = chains(d); m = min(len(v), n); df = v[:m] - base[:m]
    print(f"{os.path.basename(d.split(',')[0].rstrip('/')) + ('' if ',' not in d else ' +%d' % d.count(',')):28s} {100 * v.mean():7.2f} {100 * v.std(ddof=1) / np.sqrt(len(v)):5.2f} {c:8.0f} {c / bc:5.2f} {100 * df.mean():+18.2f} {100 * df.std(ddof=1) / np.sqrt(m):5.2f}")
