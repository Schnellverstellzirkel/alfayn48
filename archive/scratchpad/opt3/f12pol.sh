#!/bin/bash
# data agent 2026-11-25 22:20: free12 policy for play (coordinator: free12 into play now). repr_freesolve4 round 0 from the 562 roots at
# 2^-26 (heaviest real board, least-key ties, no extra roots), FREE_DUMP: every decision state (masked key, best, near), then a global
# sort by key, then the independent Python port checks the 1,000 reference rows.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pol
FREE_DUMP=$D/pol CLOS_FLOOR=26 FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=10000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve4 $D/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-330
python3 - <<PY
import numpy as np
d = np.dtype([('k','<u8'),('best','u1'),('near','u1')]); p = np.fromfile('$D/pol_r0.bin', dtype=d); p = p[np.argsort(p['k'], kind='stable')]
assert (np.diff(p['k']) > 0).all(); p.tofile('$D/f12pol_r0.bin')
nb = np.unpackbits(p['near'][:, None], axis=1).sum(1); print(len(p), 'states sorted; near holds 1 move on %.3f, 2 on %.3f, 3+ on %.3f' % tuple([(nb == 1).mean(), (nb == 2).mean(), (nb >= 3).mean()]))
PY
rm -f $D/pol_r0.bin; mv $D/pol_r0_ref.txt $D/f12pol_r0_ref.txt
python3 $D/port.py $D/f12pol_r0.bin $D/f12pol_r0_ref.txt | tail -2; ls -la $D
