#!/bin/bash
# networks agent 2026-11-23 00:35 (coordinator: layout knowledge is the lever, blk2c the closest live arm): blk2c screen and gate at value 58
# (before the g1h headline at 57), the w6 1,000 gate stays queued as it was; then w6o at 56, blk2a and blk2b at 52. Screens print to gorder2.txt.
cd /home/amipo/workspace/Glass-of-water/g2048
GV=58 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh blk2c
GV=56 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh w6o
GV=52 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh blk2a blk2b
