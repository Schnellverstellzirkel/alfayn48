#!/bin/bash
# benchmark window 4: the weight reads of the search replayed, page size by line order
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 RAYON_NUM_THREADS=8
awk '{printf "%s o9:%d o10:%d | ", $4, $14, $15}' /proc/buddyinfo; echo
for h in 1 0 1; do for m in plain pagemix mixed; do
LEAFSEQ_HUGE=$h taskset -c 0,2,4,6,8,10,12,14 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/leafseq $M/nets/j11_ema_f94.bin $M/pools/f94_3ply_31744.bin 3686 8 $m 2>&1 | tail -1 | cut -c1-190; done; done
