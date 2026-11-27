# win rate after the first board with two 1024s (and with two 512s), by arrival shape: is the --dup 10 shortcut sound for shapes 2 and 3?
import numpy as np
from collections import defaultdict
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); W = defaultdict(lambda: [0, 0])
for l in open('/mnt/steamlibrary/g2048math/techA/loss/free/c6.txt'):
    l = l.split()
    if l[5] not in ('2_3_4_5', '2_6_5_3', '2_11_4_5'): continue
    gi = int(l[0]); won = l[1] == '1'; g = d[st[gi]:z[gi]]; G = g[0::2]; ka = len(G) - 1 - int(l[2])
    C = ((G[ka:, None] >> sh) & np.uint64(15)).astype(np.int64)
    for e in (9, 10):
        if ((C == e).sum(1) >= 2).any(): W[(l[5], e)][won] += 1
for k, v in sorted(W.items()): print(k, 'games with two', 1 << k[1], ':', sum(v), 'win', round(v[1] / sum(v), 4))
