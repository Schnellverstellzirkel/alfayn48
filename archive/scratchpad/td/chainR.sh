#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 3 -- bash $S/td/expS12.sh 0 1 > $S/td/expS12_base.log 2>&1
runs/qrun.sh net 2 3 -- bash $S/td/expS12.sh 3000000 6 > $S/td/expS12.log 2>&1
