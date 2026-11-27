#!/bin/bash
# evalsrc.sh NAME... : fit lab/src/fw_NAME.bin in arm a at depths 4 and 8, with the plan-switch overlap
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
for nm in "$@"; do
  env MASTER=1 ARM=a SEGS=5,6 FIT=$L/src/fw_$nm.bin /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null \
    | grep '^depth\|^plan\|build  *64\|build  *32' > $L/src/arm_$nm.txt
  echo "$nm $(grep '^depth' $L/src/arm_$nm.txt | awk '{print $5}' | tr '\n' ' ') $(grep '^plan' $L/src/arm_$nm.txt | awk "{print \$11}" | tr '\n' ' ')"
done
