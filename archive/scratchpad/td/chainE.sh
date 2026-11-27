#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/expS2_big.log ]; do sleep 30; done
runs/qrun.sh net 2 3 -- bash $S/td/exp16.sh > $S/td/exp16.log 2>&1
