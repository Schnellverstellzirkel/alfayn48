# techniques agent: entry boards of the last 128 before 32768 (first board to move with largest tile 16384 and sum >= 32640), R copies each
import sys, numpy as np, struct
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
R = int(sys.argv[2]); out = []; ent = []
def cells(b): return [(int(b) >> (4*i)) & 15 for i in range(16)]
for gi, (a, e) in enumerate(zip(st, z)):
    g = d[a:e]; bs = g[0:-1:2]
    for t, b in enumerate(bs):
        c = cells(b)
        if max(c) == 14 and sum(1 << v for v in c if v) >= 32640:
            ent.append((gi, t, int(b))); out += [int(b)] * R; break
open(sys.argv[3], 'wb').write(struct.pack(f'<{len(out)}Q', *out))
open(sys.argv[4], 'w').write(''.join(f"{g} {t} {b:016x}\n" for g, t, b in ent))
print(len(ent), "entry boards", len(out), "games")
