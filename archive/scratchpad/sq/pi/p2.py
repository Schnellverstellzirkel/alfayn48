# probe 2: exits in uni6x's stage played on st11k's advice: what uni6x advises on the same boards
import collections
L = '/mnt/steamlibrary/g2048math/lean_sq'
af = {l.split()[0]: l.split()[1:] for l in open(f'{L}/hoprobe_af.txt')}
rows = [l.split() for l in open(f'{L}/hoprobe.txt')]
sel = [r for r in rows if r[2] == '0' and r[9] == '2']
c = collections.defaultdict(lambda: [0, 0])
for r in sel:
    a = af[r[5]]; pd = a.index(r[6]); u6, s11 = int(r[10]), int(r[11])
    if u6 == 16: k = 'uni6x gives no advice (tie)'
    elif u6 >> pd & 1: k = 'uni6x allows the same exit move'
    elif r[12] == '1' and r[13] == '1': k = 'uni6x allows only moves that stay in its list and keep the corner'
    elif r[12] == '1': k = 'uni6x allows only list-keeping moves, not all keep the corner'
    else: k = 'uni6x allows another move that also leaves'
    key = (k, 'exit off a corner' if r[4] == '0' else 'exit in a corner'); c[key][0] += 1; c[key][1] += int(r[1])
for k, (n, w) in sorted(c.items(), key=lambda x: -x[1][0]): print(f'   {k[0]:68s} {k[1]:18s} {n:3d} games, win {w / n:.3f}')
print(len(sel), 'exits on st11k advice')
