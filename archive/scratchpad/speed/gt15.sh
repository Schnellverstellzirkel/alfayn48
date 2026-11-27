#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gt/gt15.log
A="--shapes lines,squares,L,T,S --stages 11,12,13,14 --sums 24576,28672,30720,31744 --big L5@3,P5@3,L5@4,P5@4,L5@5,P5@5,L5@6,P5@6,L5@7,P5@7,L5@8,P5@8"
E="--load /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gt/g.bin.r3 --ahead 2 --evalpool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --evalmin 14 --evalend 15"
other() { nvidia-smi --query-compute-apps=pid --format=csv,noheader | wc -l; }
for X in "--evalsums --eval 1000" "--eval 1000" "--evalsums --eval 4000" "--evalsums --eval 16000"; do n=$(other); /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gputd11 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gt/x.bin 0 7 $A $E $X 2>&1 | grep -a "eval" | sed "s/| tile sum[^|]*//; s/^gputd/$X (other GPU jobs at its start: $n)   /" >> $L; done
