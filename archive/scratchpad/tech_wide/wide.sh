#!/bin/bash
# techniques agent A 2026-11-22: wide frames for the 128 step and the cascade (measurement only). W7 = chain 14..7, W8 = chain 14..8 chained on W7.
# Placements: the narrow f94c ones, every path of adjacent cells for the tail under a top row or a 2x2 corner block, and macroxue's PDF shapes.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_wide; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_wide; mkdir -p $O
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
G2048_PROBEOUT=$D/x7.txt $T solve $D/W7.txt $W 8x6 $O/x.pol --prob 0 --values $O/W7.val --probe $D/wp.bin | grep -v half-sum | tail -4
G2048_PROBEOUT=$D/x8.txt $T solve $D/W8.txt $W 8x6 $O/x.pol --prob 0 --next $D/W7.txt:$O/W7.val --probe $D/wp.bin | grep -v half-sum | tail -4
rm -f $O/x.pol
