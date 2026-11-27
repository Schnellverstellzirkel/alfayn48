#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
runs/speed_check_luck.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_ref4 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_t8 256 256 plain gpuflight fold
BIN=luck_t8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gfplay2.sh "256 1.0 1500" "512 0.5 1500"
