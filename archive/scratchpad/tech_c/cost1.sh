#!/bin/bash
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_r3.txt 4 0.05 0:5,1:5,2:5
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j6.txt 6 0.02
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j7.txt 7 0.01
$C/judge.sh $C/luckc $C/cost8.txt $C/runs/c8_j6b.txt 6 0.005
