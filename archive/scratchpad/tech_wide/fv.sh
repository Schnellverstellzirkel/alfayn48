#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_wide; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
G2048_PROBEOUT=$D/f8.txt $T solve $R/f94c_g7_14_13_12_11_10_9_8.txt $W 8x6 $O/y.pol --prob 0 --next $R/f94c_g7_14_13_12_11_10_9_8_7.txt:$O/v87.val --probe $D/fv.bin | grep probe
G2048_PROBEOUT=$D/f7.txt $T solve $R/f94c_g7_14_13_12_11_10_9_8_7.txt $W 8x6 $O/y.pol --prob 0 --probe $D/fv.bin | grep probe; rm -f $O/y.pol
