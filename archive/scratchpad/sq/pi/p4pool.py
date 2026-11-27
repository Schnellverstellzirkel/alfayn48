# p4 (Lean 2026-11-27): every no-build corner leave of the 16384 at tile sums 28928 to 32639 (cleaves.txt: a corner-keeping move
# existed, no merge making 512 or more in the next 4 moves). Pairs: X = the played afterstate, S = one corner-keeping afterstate,
# 16 seeds per (leave, alternative), same seed and game index.
import struct
L = '/mnt/steamlibrary/g2048math/lean_sq'
rows = [l.split() for l in open(f'{L}/cleaves.txt')]
X, S, idx = [], [], []
for i, r in enumerate(rows):
    s = int(r[2])
    if s >= 32640 or r[5] == '0' or int(r[8]) >= 9: continue
    for j, a in enumerate(r[14].split(',')):
        for k in range(16): X.append(int(r[13], 16)); S.append(int(a, 16)); idx.append(f'{i} {r[0]} {r[1]} {s} {r[3]} {j} {k}')
open(f'{L}/p4_idx.txt', 'w').write('\n'.join(idx) + '\n')
for n, v in (('X', X), ('S', S)): open(f'{L}/p4_{n}.bin', 'wb').write(b''.join(struct.pack('<Q', x) for x in v))
print(len({x.split()[0] for x in idx}), 'leaves', len(X), 'pairs')
