# techniques agent A: class split of the networks agent's umm data (read only). Search move minus table move per board, and the
# joint sweep (each setting minus the base, by entry board). Sweep marks need z >= 3 (30 settings x about 25 classes).
import sys, math, struct, collections
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src = open(S + '/tech_cls/split.py').read(); exec(src[:src.index('# 1. return')])
def report2(name, rows, zmark):
    keys = collections.defaultdict(list)
    for b, d, extra in rows:
        cl = classes(b); cl.update(extra)
        for k, v in cl.items(): keys[(k, v)].append(d)
    hits = []
    for (k, v), ds in keys.items():
        n = len(ds)
        if n < 20: continue
        mu = np.mean(ds); se = np.std(ds, ddof=1) / math.sqrt(n)
        if se > 0 and mu / se >= zmark: hits.append(f"  ** {k}={v}: n {n} | {100*mu:+.2f} +- {100*se:.2f} | z {mu/se:+.1f}")
    print(f"=== {name}: {len(rows)} units, mean {100*np.mean([r[1] for r in rows]):+.2f}" + ("" if hits else " | no class at z >= %g" % zmark))
    for h in hits: print(h)
allrows = []
for band in ('big', 'mid', 'top'):
    L = [l.split() for l in open(f'{S}/ub_{band}.txt')]
    A = [int(l.split()[0]) for l in open(f'{S}/ub_{band}_A.out')]; B = [int(l.split()[0]) for l in open(f'{S}/ub_{band}_B.out')]
    rows = []
    for l, a, b in zip(L, A, B):
        bs, ns = float(l[7]), float(l[8]); g = (ns - bs) / max(abs(ns), 1.0)
        gap = '<1%' if g < 0.01 else '1-5%' if g < 0.05 else '5-20%' if g < 0.2 else '20%+'
        rows.append((int(l[3], 16), b - a, {'gap': gap, 'tablemove': 'LRUD'[int(l[5])] if l[5].isdigit() and int(l[5]) < 4 else l[5], 'searchmove': 'LRUD'[int(l[6])] if l[6].isdigit() and int(l[6]) < 4 else l[6]}))
    report2(f'umm {band} band (search move minus table move)', rows, 2); allrows += rows
report2('umm all bands', allrows, 2)
d = open('/mnt/steamlibrary/g2048math/pools/r4w_28672_a.bin', 'rb').read(); ent = struct.unpack(f'<{len(d)//8}Q', d)
w0 = [int(l.split()[0]) for l in open(f'{S}/ls_0.out')]
conf = {k: open(f'{S}/ls_{k}.conf').read().strip().replace('\n', ' ') for k in range(1, 31)}
for k in range(1, 31):
    wk = [int(l.split()[0]) for l in open(f'{S}/ls_{k}.out')]
    report2(f'sweep setting {k} ({conf[k][:90]})', [(e, y - x, {}) for e, x, y in zip(ent, w0, wk)], 3)
