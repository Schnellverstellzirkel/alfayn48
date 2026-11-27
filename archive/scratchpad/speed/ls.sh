#!/bin/bash
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for m in "$@"; do if [ $m = small ]; then export G2048_HUGE=0; else unset G2048_HUGE; fi
${PIN:-} /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/leafseq $M/nets/j11_ema_f94.bin $M/pools/f94_3ply_31744.bin ${NB:-3686} ${REP:-3} plain mixed pagemix 2>&1 | cut -c1-200; done
