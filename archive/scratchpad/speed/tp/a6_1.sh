#!/bin/bash
# 1: gputd trains a small table with R6 and A6 beside L5 and P5 in two stages, writes its layout
T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/a6; A="--shapes lines,squares,L,T,S --stages 5,6,7 --sums 200,400 --big L5@3,P5@3,R6@3,A6@3,L5@4,P5@4,R6@4,A6@4"
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/gputd_a6 $T/g.bin 80000 7 $A --rounds 1 --rawout $T/g.raw --layout $T/g_layout.txt > $T/train.out 2>&1; grep -a "games |" $T/train.out | tail -1 | cut -c1-160 > $T/1.log; grep -c "bigshape A6 cells 6" $T/g_layout.txt >> $T/1.log
