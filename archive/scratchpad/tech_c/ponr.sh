#!/bin/bash
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
$C/judge.sh $C/luckc $C/b_ponr.txt $C/runs/r3_ponr.txt 4 0.05 0:5,1:5,2:5
$C/judge.sh $C/luckc $C/b_ponr.txt $C/runs/j8_ponr.txt 8 0.005
$C/judge.sh $C/luckc $C/b_ponr.txt $C/runs/j10_ponr.txt 10 0.001
