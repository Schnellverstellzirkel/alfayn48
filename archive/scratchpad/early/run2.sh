#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/early
for k in 1 3 4; do tail -n +1001 $S/$1_${k}_one.hex > $S/$1_${k}_one2k.hex; /mnt/steamlibrary/g2048math/tgt_lean/release/fillsurv $S/$1_${k}_one2k.hex $S/$1_${k}b.surv 10; done
