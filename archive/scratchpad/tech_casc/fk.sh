#!/bin/bash
# techniques agent A 2026-11-22: exact probability (frame placements only, a goal 128 that touches its twin = 1, other exits 0) of the cascade frames 14..8 and 14..7, chained.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_casc; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
G2048_PROBEOUT=$D/k7.txt $T solve $R/f94c_g7_14_13_12_11_10_9_8_7.txt $W 8x6 $M/tech_casc/q7.pol --prob 0 --values $M/tech_casc/q7.val --probe $D/kids.bin 2>&1 | grep -v "half-sum" | tail -5
G2048_PROBEOUT=$D/k8.txt $T solve $R/f94c_g7_14_13_12_11_10_9_8.txt $W 8x6 $M/tech_casc/q8.pol --prob 0 --next $R/f94c_g7_14_13_12_11_10_9_8_7.txt:$M/tech_casc/q7.val --probe $D/kids.bin 2>&1 | grep -v "half-sum" | tail -5
