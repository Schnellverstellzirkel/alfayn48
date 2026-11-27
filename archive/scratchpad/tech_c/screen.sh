#!/bin/bash
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
$C/judge.sh $C/luckc $C/b_breaks.txt $C/runs/r3_bk.txt 4 0.05 0:5,1:5,2:5
$C/judge.sh $C/luckc $C/b_breaks.txt $C/runs/j8_bk.txt 8 0.005
for k in 00 01 02 03; do
$C/judge.sh $C/luckc $C/bl_$k $C/runs/r3_$k.txt 4 0.05 0:5,1:5,2:5
$C/judge.sh $C/luckc $C/bl_$k $C/runs/j8_$k.txt 8 0.005
done
