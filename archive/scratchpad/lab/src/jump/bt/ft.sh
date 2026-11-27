#!/bin/bash
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/bt; P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/all/fw_all.bin; K=$B/games_k8_7_6.tsv; O=$B/games_8.tsv; V=$B/games_opt.tsv
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_i.bin $P 1e4 0.03 3 $K:1 | tail -1
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_ii.bin $P 1e4 0.03 3 $O:1 | tail -1
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_iii.bin $P 1e4 0.03 3 $K:5/6 $O:1/6 | tail -1
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/fit4.py $B/fw_iv.bin $P 1e4 0.03 3 $V:5/6 $O:1/6 | tail -1
