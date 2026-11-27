#!/bin/bash
# runj.sh NAME JUMP [FIT] : arm a on stage 128 and every later segment, V* or FIT at the leaves, plus JUMP after the arrival of the 256
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump
nm=$1; jp=$2; ft=$3
env ARM=a SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 JUMP=$jp MASTER=1 MSTAT=1 GSTAT=20000 ${ft:+FIT=$ft} /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null \
  | grep '^depth\|^plan\|^arrival\|^boundary\|^    ' > $J/all/r_$nm.txt
echo "$nm $(grep "^depth" $J/all/r_$nm.txt | awk '{print $5}' | tr '\n' ' ')"
