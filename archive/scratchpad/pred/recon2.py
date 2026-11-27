# architecture's base run (split28672): deaths by band of the last afterstate, CUT and OFF on it
import numpy as np, collections
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); frame = v['frame']
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/ca_cut/'
won = [int(l.split()[0]) for l in open(D + 'base.out')]
last = {}
with open(D + 'base.src') as f:
    for l in f:
        p = l.split(' ', 4); last[int(p[0])] = int(p[3], 16)
cells = lambda b: [(b >> (4 * i)) & 15 for i in range(16)]
C = collections.Counter(); X = []; K = []
for g, a in last.items():
    if won[g]: continue
    c = cells(a); s = sum(1 << x for x in c if x)
    k = 'before 28672' if s < 28672 else '28672 to 31743' if s < 31744 and 15 not in c else '31744 and up'
    C[k] += 1; X.append(c); K.append(k)
F = frame(np.array(X, dtype=np.int16)); K = np.array(K)
n = len(won); nl = len(X)
print(f"{n} games, {sum(won)} won, {nl} lost (all lost games, not only those that differ)")
for k in ('before 28672', '28672 to 31743', '31744 and up'):
    m = K == k
    print(f"  {k:15s} {m.sum():4d} deaths ({100*m.sum()/nl:.1f}% of deaths): last afterstate CUT {100*F['cut'][m].mean():.1f}%, OFF {100*F['off'][m].mean():.1f}%, CUT or OFF {100*(F['cut']|F['off'])[m].mean():.1f}%")
m = K == '28672 to 31743'
print(f"  CUT in the band as a share of all deaths: {100*(F['cut'] & m).sum()/nl:.1f}%")
