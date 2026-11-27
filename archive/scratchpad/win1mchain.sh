#!/bin/bash
# networks agent 2026-11-22: the win-target fit, queued behind the blk2 gates (value 40)
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_TDCOW=1
runs/qrun.sh net 4 12 --value 40 -- bash $S/win1mfit.sh > $S/win1mfit.txt 2>&1
