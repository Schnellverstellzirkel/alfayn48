# pool for an exact solve of the three arrival shapes from 32512: every board (to move) from the six-tile arrival to the end of
# the games of shapes 2 and 3 and of 150 random shape-1 games; probes = the first board at 32512 or more of every such game.
import numpy as np, random
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
L = [l.split() for l in open('/mnt/steamlibrary/g2048math/techA/loss/free/c6.txt')]
random.seed(7); s1 = [l for l in L if l[5] == '2_3_4_5']; pick = random.sample(s1, 150) + [l for l in L if l[5] in ('2_6_5_3', '2_11_4_5')]
pool = []; probe = []; meta = open('probe_meta.txt', 'w')
for l in pick:
    gi = int(l[0]); g = d[st[gi]:z[gi]]; G = g[0::2]; ka = len(G) - 1 - int(l[2]); B = G[ka:]
    C = ((B[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(C > 0, 1 << C, 0).sum(1)
    pool.append(B); i5 = np.flatnonzero(s >= 32512)
    if len(i5): probe.append(B[i5[0]]); meta.write(f'{gi} {l[1]} {l[5]} {format(int(B[i5[0]]), "016x")}\n')
np.concatenate(pool).astype('<u8').tofile('pool_shapes.bin'); np.array(probe, '<u8').tofile('probe_shapes.bin')
print(sum(len(p) for p in pool), 'pool boards', len(probe), 'probes')
