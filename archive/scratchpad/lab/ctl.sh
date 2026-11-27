#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
for k in 2 8; do LEAFH=$k ARM=a SEGS=5,6 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null | grep '^depth\|build  *64\|build  *32' > $L/arm_leafh$k.txt; echo "leafh$k $(grep '^depth' $L/arm_leafh$k.txt | awk '{print $5}' | tr '\n' ' ')"; done
