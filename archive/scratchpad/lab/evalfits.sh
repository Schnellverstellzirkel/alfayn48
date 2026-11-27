#!/bin/bash
# evalfits.sh NAME... : put each fit lab/fw_NAME.bin in arm a (builds of the 64 and 32) at depths 4 and 8.
# A name that starts with "search" is on the heuristic scale and goes in with FITRAW.
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
for nm in "$@"; do
  if [[ $nm == search* ]]; then R=1; else R=; fi
  env ARM=a SEGS=5,6 FIT=$L/fw_$nm.bin ${R:+FITRAW=1} /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null \
    | grep '^depth\|build  *64\|build  *32' > $L/arm_$nm.txt
  echo "$nm $(grep '^depth' $L/arm_$nm.txt | awk "{print \$5}" | tr '\n' ' ')"
done
