#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/expG_big.log ]; do sleep 20; done
runs/qrun.sh net 2 3 -- bash $S/td/expG.sh big6 --big L5@3,P5@3,R6@3 > $S/td/expG_big6.log 2>&1
