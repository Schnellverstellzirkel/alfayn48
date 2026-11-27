#!/bin/bash
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump
nm=$1; arm=$2; ft=$3
env ARM=$arm SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 COND=8 CLASSES=${CL:-105,106,107,7,6,5,4,3,all} CKINDS=${KINDS:-r8} ${ft:+FIT=$ft} /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 8 1 2>/dev/null | grep '^cond' > $J/dk/rule_$nm.txt; echo "$nm done"
