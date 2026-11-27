#!/bin/bash
# ev.sh NAME: P at depth 4 and 8 with the fine-tuned fit, by build, and the k8 filter on builds 128 and 64 on top
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/bt; nm=$1
env ARM=a FIT=$B/fw_$nm.bin SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 MASTER=1 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 4,8 1 2>/dev/null | grep '^depth\|^plan\|^    ' > $B/e_$nm.txt
env ARM=a FIT=$B/fw_$nm.bin SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 COND=8 CLASSES='7|6' CKINDS=k8 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 8 1 2>/dev/null | grep '^cond' > $B/c_$nm.txt
echo "$nm $(grep '^depth' $B/e_$nm.txt | awk '{print $5}' | tr '\n' ' ') filter: $(grep -o 'change [-+0-9.]*' $B/c_$nm.txt)"
