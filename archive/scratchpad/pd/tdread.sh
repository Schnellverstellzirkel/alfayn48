#!/bin/bash
# networks agent 2026-11-25 22:05: read the saved tdlong.bin with the same held-out readings (no affine map, no training).
# If the readings match epoch 20 of tdlong.txt, the file is the trained net and the play collapse is the net in play.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDEXP=2 RAYON_NUM_THREADS=4
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
$S/pd/tdtrace_exp6 $S/pd/tdlong.bin 8x6 /dev/null --tables 6,7,8,9,10 --lo 30720 --hi 65536 --eta 0.01 --epochs 0 --hold 20 $M/traces/base/c_a81d905e0877_empty_4000_1.tr
