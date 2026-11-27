#!/bin/bash
# cond.sh NAME [FIT]: base depth 8, depth 2/4/6 on one class at a time; NOISE from the environment
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump
nm=$1; ft=$2
env ARM=a SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 COND=8 CLASSES=107,7,6,5,4,3,2,1,0,lm2,lm3,lm4 CKINDS=d2,d4,d6 ${ft:+FIT=$ft} /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 2,4,6,8 1 2>/dev/null | grep '^cond' > $J/dk/c_$nm.txt
echo "$nm done"
