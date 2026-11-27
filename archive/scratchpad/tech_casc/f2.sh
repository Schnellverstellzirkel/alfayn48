#!/bin/bash
# techniques agent A 2026-11-22: chained probability frames from the 512 step to the cascade (14..9 -> 14..9_7 -> 14..9_7_7 -> 14..8 -> 14..7), probe = p2.bin
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_casc; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
F=f94c_g7_14_13_12_11_10_9
run() { n=$1; shift; G2048_PROBEOUT=$D/w_$n.txt $T solve $R/$n.txt $W 8x6 $O/x.pol --prob 0 --probe $D/p2.bin "$@" 2>&1 | grep -v "half-sum" | tail -4; }
run ${F}_8_7 --values $O/v87.val
run ${F}_8 --next $R/${F}_8_7.txt:$O/v87.val --values $O/v8.val
run ${F}_7_7 --next $R/${F}_8.txt:$O/v8.val --values $O/v977.val
run ${F}_7 --next $R/${F}_7_7.txt:$O/v977.val --values $O/v97.val
run ${F} --next $R/${F}_7.txt:$O/v97.val
rm -f $O/x.pol
