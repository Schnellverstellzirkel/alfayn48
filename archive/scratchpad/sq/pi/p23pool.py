# pools for the two follow-ups (Lean 2026-11-27), paired by seed and game index as in probe 1:
# p2: uni6x stage exits on st11k's advice (43): X = the exit afterstate, S = each list-keeping afterstate, 32 seeds each
# p3: uni6x stage forced exits with the 16384 off its corner and a safer keeping move at the choice board (36): X = the played
#     afterstate there, S = the safer list-keeping afterstate, 64 seeds each
import struct
L = '/mnt/steamlibrary/g2048math/lean_sq'
rows = [l.split() for l in open(f'{L}/hoprobe2.txt')]
af = {l.split()[0]: l.split()[1:] for l in open(f'{L}/hoprobe_af.txt')}
def write(name, X, S, idx):
    open(f'{L}/{name}_idx.txt', 'w').write('\n'.join(idx) + '\n')
    for n, v in (('X', X), ('S', S)): open(f'{L}/{name}_{n}.bin', 'wb').write(b''.join(struct.pack('<Q', x) for x in v))
    print(name, len(X), 'pairs')
X, S, idx = [], [], []
sel = [r for r in rows if r[2] == '0' and r[9] == '2']
for r in sel:
    a = af[r[5]]; assert r[6] in a
    for d in range(4):
        if int(r[8]) >> d & 1:
            for k in range(32): X.append(int(r[6], 16)); S.append(int(a[d], 16)); idx.append(f'{r[0]} {r[1]} {d} {k} {r[4]}')
print(len(sel), 'st11k boards'); write('p2', X, S, idx)
X, S, idx = [], [], []
sel = [r for r in rows if r[2] == '0' and r[8] == '0' and r[4] == '0' and r[14] != '99' and float(r[20]) < float(r[19]) - 1e-9]
for r in sel:
    for k in range(64): X.append(int(r[25], 16)); S.append(int(r[26], 16)); idx.append(f'{r[0]} {r[1]} {r[24]} {k} {r[15]}')
print(len(sel), 'forced-exit choice boards'); write('p3', X, S, idx)
