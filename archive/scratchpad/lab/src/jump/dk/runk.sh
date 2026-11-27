#!/bin/bash
# runk.sh NAME [FIT] : arm a on every segment, depths 1,2,3,4,6,8, per-segment decision costs (MASTER); NOISE / DEADC from the environment
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump
nm=$1; ft=$2
env ARM=a SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 MASTER=1 ${ft:+FIT=$ft} /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 1,2,3,4,6,8 1 2>/dev/null \
  | grep '^depth\|^plan\|^    ' > $J/dk/r_$nm.txt
echo "$nm $(grep "^depth" $J/dk/r_$nm.txt | awk '{print $5}' | tr '\n' ' ')"
