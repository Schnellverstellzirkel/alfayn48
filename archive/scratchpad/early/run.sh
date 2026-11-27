#!/bin/bash
# exact danger on 1,000 one-merge first boards of visits per band, one player per call
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/early
for k in 0 1 2 3 4; do head -1000 $S/$1_${k}_one.hex > $S/$1_${k}_one1k.hex; /mnt/steamlibrary/g2048math/tgt_lean/release/fillsurv $S/$1_${k}_one1k.hex $S/$1_${k}.surv 10; done
