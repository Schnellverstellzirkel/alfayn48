#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2
PLAYER_FLIGHT=0 bash runs/player.sh 1893 41123 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_A.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_poolA.bin --pafter > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_A.txt 2>&1
echo "exit $?" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_A.txt
