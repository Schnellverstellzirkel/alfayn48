# probe 1 pools: the 80 search exits on uni6x tie boards (h 0, src 6, keep > 0, exit with the largest tile off a corner).
# Pair i = (exit line, staying move d, replicate r): pool X holds the exit afterstate, pool S the afterstate of d. Same seed, same index.
import struct, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'
R = int(sys.argv[1])
rows = [l.split() for l in open(f'{L}/hoprobe.txt')]
af = {l.split()[0]: l.split()[1:] for l in open(f'{L}/hoprobe_af.txt')}
sel = [r for r in rows if r[2] == '0' and int(r[8]) > 0 and r[9] == '6' and r[4] == '0']
X, S, idx = [], [], []
for r in sel:
    pb, y, keep = r[5], r[6], int(r[8]); a = af[pb]
    assert y in a, (pb, y)
    for d in range(4):
        if keep >> d & 1:
            for k in range(R): X.append(int(y, 16)); S.append(int(a[d], 16)); idx.append(f'{r[0]} {r[1]} {d} {k}')
open(f'{L}/p1_idx.txt', 'w').write('\n'.join(idx) + '\n')
for n, v in (('X', X), ('S', S)): open(f'{L}/p1_{n}.bin', 'wb').write(b''.join(struct.pack('<Q', x) for x in v))
print(len(sel), 'boards', len(X), 'pairs')
