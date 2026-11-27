#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/ev_g12_r6.log ]; do sleep 15; done
runs/qrun.sh net 1 2 -- bash $S/td/ev.sh ev_g9x_r5 $S/td/L9.txt $S/td/g9x.bin.r5 1000 > $S/td/ev_g9x_r5.log 2>&1
