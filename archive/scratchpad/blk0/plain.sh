#!/bin/bash
# plain.sh NAME NETPATH (networks agent 2026-11-23 07:40): the net alone with plain rung-3 search (4-ply, --plyempty 0:5,1:5,2:5
# --cprob 0.05), no frames, no tables, no envelope: 200 games from empty, seed 35001. Question: do the blk0 nets collapse on their own,
# or only inside the hybrid player whose frames and tables carry our row plan?
cd /home/amipo/workspace/Glass-of-water/g2048
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/blk0
. runs/player.conf
env G2048_HUGE=0 G2048_NETSHARE=0 $BIN $2 8x6 200 35001 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256 --out $D/p_$1.out > $D/p_$1.log 2>&1
echo "plain $1: $(awk '{s+=$1} END {print s}' $D/p_$1.out) of $(wc -l < $D/p_$1.out) won | $(grep -o '16384 [0-9.]*%' $D/p_$1.log | head -1)"
