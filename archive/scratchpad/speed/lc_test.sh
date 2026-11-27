#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_rec $M/nets/j11_ema_f94.bin 8x6 40 3 3 --pool $M/pools/f94_3ply_31744.bin --lazy --luck2 weights/x19x.bin --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test.out --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test.trace 2>&1 | grep "^luck | /" | cut -c100-220
for m in v1 v2 v3; do flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test.trace weights/x19x.bin 8x6 $m /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test_$m.col 2>&1 | grep "^luckcol"; done
python3 - <<PY
import numpy as np
D=np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test.out',ndmin=2); R=D[:,4+33:4+66]
for m in ('v1','v2','v3'):
    C=np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lc_test_%s.col'%m,ndmin=2); print(m, 'games', C.shape[0], 'largest difference from the --luck2 column: %.3g'%np.abs(C-R).max(), 'correlation of the game sums with it: %.4f'%np.corrcoef(C.sum(1),R.sum(1))[0,1])
PY
