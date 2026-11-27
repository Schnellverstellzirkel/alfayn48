#!/bin/bash
# ts1r = ts1 with G2048_TSREL=1 (errors centred per board: the order of the moves, not the level). ts1 (networks agent 2026-11-23, STRATEGY round 2 idea 1, coordinator's first build): TreeStrap of f94 on tables 6 to 10 (tile sums
# 30720 up), root boards 30720 to 32768 from 12 rung-4 trace files (r4_s30003 held out for tdalt), depth 2 (3-ply targets for the
# root afterstates, 2-ply for the depth-2 ones), eta 0.005, 2 passes, 100,000 roots.
export G2048_TSREL=1 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_FASTSEARCH=0 G2048_NETSHARE=0
T=/mnt/steamlibrary/g2048math/traces; D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts
/mnt/steamlibrary/g2048math/tgt_net/release/treestrap /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $D/ts1r_f94.bin --tables 6,7,8,9,10 --lo 30720 --hi 32768 --depth 2 --eta 0.005 --passes 2 --boards 100000 $(ls $T/r4_s300*.bin | grep -v s30003)
