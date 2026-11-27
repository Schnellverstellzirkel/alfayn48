#!/bin/bash
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j8.txt 8 0.005
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j9.txt 9 0.002
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j10.txt 10 0.001
$C/roll.sh $C/luckc $C/cost8.bin rc_r3 8 5 4 0.05 --plyempty 0:5,1:5,2:5
$C/roll.sh $C/luckc $C/cost8.bin rc_j7 8 5 7 0.01
$C/roll.sh $C/luckc $C/cost8.bin rc_j8 8 5 8 0.005
