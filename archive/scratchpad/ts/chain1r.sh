#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh net 4 9 --value 56 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts/fit1r.sh > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts/fit1r.txt 2>&1
runs/qrun.sh net 4 9 --value 56 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts/alt1r.sh > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts/alt1r.txt 2>&1
echo "chain1r done $(date +%H:%M)"
