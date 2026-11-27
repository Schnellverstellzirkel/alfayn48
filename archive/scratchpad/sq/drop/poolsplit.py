# poolsplit.py POOL NEXTMASK [BANDS] (Lean 2026-11-26): the exit pool of a table (POOL.bin.y afterstates, POOL.v codes 0 death,
# 1 home, 2 away) split by whether the exit afterstate lies in the family of the next table NEXTMASK (dropstat probe), per tile
# sum band: exits, home share, away share, mean surv1.
import sys, subprocess, numpy as np, collections
P, NX = sys.argv[1], sys.argv[2]
y = np.fromfile(P + '.bin.y', '<u8'); v = np.fromfile(P + '.v', 'u1'); assert len(y) == len(v)
hx = [f'{int(b):016x}' for b in y]; inn = {}
for i in range(0, len(hx), 2000):
    out = subprocess.run(['/mnt/steamlibrary/g2048math/tgt_lean/release/dropstat', 'probe', NX, '--'] + hx[i:i + 2000], capture_output=True, text=True).stdout
    for l in out.splitlines(): h = l.split()[0]; inn[h] = l.rsplit(': ', 1)[1].strip() != '-'
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def merge(c): return any((i % 4 < 3 and c[i + 1] == c[i]) or (i < 12 and c[i + 4] == c[i]) for i in range(16))
def s1(b):
    c = cells(b); e = [i for i in range(16) if c[i] == 0]
    if len(e) != 1: return 1.0
    return sum(p * merge(c[:e[0]] + [t] + c[e[0] + 1:]) for t, p in ((1, 0.9), (2, 0.1)))
ts = np.array([sum(1 << t for t in cells(b) if t) for b in y]); s = np.array([s1(b) for b in y]); n = np.array([inn[h] for h in hx])
B = [tuple(int(float(x)) for x in l.split()[:2]) for l in open(sys.argv[3])] if len(sys.argv) > 3 else [(0, 1 << 20)]
n.astype('u1').tofile(P + '.in_' + NX.rstrip('/').rsplit('/',1)[1] + '.u8')
print(f"flags written to {P}.in_{NX.rstrip('/').rsplit('/',1)[1]}.u8")
print(f"pool {len(y)}, in {NX.rsplit('/',1)[1]}'s family {n.sum()}")
for lo, hi in B:
    r = [f"{lo}-{hi}"]
    for lab, m in (('in', n), ('out', ~n)):
        i = (ts >= lo) & (ts <= hi) & m
        r.append(f"{lab}: n {i.sum():5d} home {np.mean(v[i]==1) if i.sum() else float('nan'):.3f} away {np.mean(v[i]==2) if i.sum() else float('nan'):.3f} S1 {s[i].mean() if i.sum() else float('nan'):.3f}")
    print(' | '.join(r))
