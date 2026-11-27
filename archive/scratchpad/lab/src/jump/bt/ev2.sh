#!/bin/bash
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/bt; nm=$1; f2=$2
env ARM=a FIT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/all/fw_all.bin FIT2=$B/fw_$f2.bin FIT2SEGS=7,6,5,4,3,2,1,0 SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 MASTER=1 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null | grep '^depth\|^plan\|^    ' > $B/e_$nm.txt
echo "$nm $(grep '^depth' $B/e_$nm.txt | awk '{print $5}' | tr '\n' ' ')"
