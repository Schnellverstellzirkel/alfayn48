#!/bin/bash
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/bt; P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/all/fw_all.bin
DRAW=1 python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_i1.bin $P 1e4 0.03 3 $B/games_k8_7_6.tsv:1 | tail -1
DRAW=1 python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_ii1.bin $P 1e4 0.03 3 $B/games_8.tsv:1 | tail -1
$B/ev2.sh pa_i1 i1; $B/ev2.sh pa_ii1 ii1
