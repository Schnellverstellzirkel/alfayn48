# self-test of the bag key: every kept no-gap board at level L must find its (canonical arrangement, count vector) class in bag_L{L}
import numpy as np, sys
exec(open(sys.argv[0].replace('bagtest.py', 'reachoos.py')).read().split('def chain(')[0])
L = int(sys.argv[1]); G = 8 - L
k = np.fromfile(f'keep9999v_L{L}.bin', [('k', '<u8'), ('v', '<f4'), ('m', '<f4')])
bg = np.fromfile(f'bag_L{L}.bin', [('a', '<u8'), ('c', '<u8'), ('v', '<f4'), ('n', '<u4')])
E = np.stack([((k['k'] >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
ng = presence(E, G) == (1 << (G - 1)) - 1; E = E[ng]; kv = k['v'][ng]
A = np.where(E >= G, E, 0).astype(np.int8); ca = canon(A)
cv = np.zeros(len(E), np.uint64)
for i in range(16):
    e = E[:, i].astype(np.uint64); fr = E[:, i] < G; cv += np.where(fr, np.uint64(1) << (np.uint64(4) * e), np.uint64(0))
key = set(zip(bg['a'].tolist(), bg['c'].tolist())); hit = np.array([(a, c) in key for a, c in zip(ca.tolist(), cv.tolist())])
print(f'level {L}: {ng.sum()} kept no-gap boards, bag classes {len(bg)}; class found for {hit.mean():.6f} of them')
