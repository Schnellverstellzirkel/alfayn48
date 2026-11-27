#!/bin/bash
# techniques agent A 2026-11-22: upper-bound pass (G2048_PROBUP=1, --prob 1: every exit and every goal merge worth 1), frames 14..7 and 14..8 chained, probe = p2.bin + kids.bin
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_casc; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_PROBUP=1 G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
F7=$R/f94c_g7_14_13_12_11_10_9_8_7.txt; F8=$R/f94c_g7_14_13_12_11_10_9_8.txt
G2048_PROBEOUT=$D/u7.txt $T solve $F7 $W 8x6 $O/u.pol --prob 1 --values $O/u87.val --probe $D/up.bin | grep -v half-sum | tail -3
G2048_PROBEOUT=$D/u8.txt $T solve $F8 $W 8x6 $O/u.pol --prob 1 --next $F7:$O/u87.val --probe $D/up.bin | grep -v half-sum | tail -3
rm -f $O/u.pol
