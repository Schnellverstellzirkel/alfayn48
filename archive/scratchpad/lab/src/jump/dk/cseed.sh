#!/bin/bash
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/dk
for sd in "$@"; do env NSEED=$sd NOISE=0.1 ARM=a SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 COND=8 CLASSES=7,4,3,2,1,0 CKINDS=d4,d6 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,6,8 1 2>/dev/null | grep '^cond' > $J/cs_$sd.txt; echo "seed $sd done"; done
