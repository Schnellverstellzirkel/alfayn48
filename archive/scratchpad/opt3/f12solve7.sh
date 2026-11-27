#!/bin/bash
# data agent 2026-11-25 22:12: free12 growth rounds (part B of f12solve6, stopped for the policy dump). repr_freesolve4 from the 562 roots
# at 2^-26, tech A's 24 probes and 12 extra roots, 4 rounds of bounded RTDP growth from lambda 1/16 (retry at lambda/4 past FREE_RMAX
# 6e7 or FREE_LMAX 1e7). Every round's policy is dumped (f12pol/grow_r{R}.bin, same format as f12pol_r0.bin) and sorted after the run.
# Memory: round 0 peaked at 3.4 GB real at 47M; round 1 adds the 0.75 GB policy, up to about 5.1 GB at 6e7.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pol
FREE_DUMP=$D/grow FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/split/parting_after.txt FREE_EXTRA=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/parting_boards.bin CLOS_FLOOR=26 FREE_LAMBDA=0.0625 FREE_ROUNDS=4 FREE_RMAX=60000000 FREE_LMAX=10000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve4 $D/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-330
for f in $D/grow_r*.bin; do python3 -c "
import numpy as np, sys
d = np.dtype([('k','<u8'),('best','u1'),('near','u1')]); p = np.fromfile('$f', dtype=d); p = p[np.argsort(p['k'], kind='stable')]; assert (np.diff(p['k']) > 0).all(); p.tofile('$f'); print('$f', len(p), 'sorted')"
  python3 $D/port.py $f ${f%.bin}_ref.txt | tail -1; done
