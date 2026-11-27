#!/bin/bash
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
$C/judge.sh $C/luckc $C/j10_bk_in.txt $C/runs/j10_bk.txt 10 0.001
$C/judge.sh $C/luckc $C/j10_in.txt $C/runs/j10_late.txt 10 0.001
