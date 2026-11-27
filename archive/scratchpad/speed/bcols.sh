#!/bin/bash
# bcols.sh PREFIX: more luck columns for the continuations of a split run, from the trace of stage B (GPU, short)
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
P=$1; L="flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock"
$L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol ${P}_b.trace weights/x19x.bin 8x6 v2 ${P}_b_v2.col --fine 31744:128 ${P}_b_v2.fcol 2>&1 | grep "^luckcol\|panick\|error"
$L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol ${P}_b.trace weights/x19x.bin 8x6 v1 ${P}_b_v1.col --fine 31744:128 ${P}_b_v1.fcol 2>&1 | grep "^luckcol\|panick\|error"
$L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol ${P}_b.trace $M/nets/j11_ema_f94.bin 8x6 u2 ${P}_b_u2.col --fine 31744:128 ${P}_b_u2.fcol 2>&1 | grep "^luckcol\|panick\|error"
