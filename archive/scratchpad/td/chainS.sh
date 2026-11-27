#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for r in 2 4 6; do
  until [ -s $S/td/g12.bin.r$r ]; do sleep 15; done; sleep 5
  runs/qrun.sh net 1 2 -- bash $S/td/ev.sh ev_g12_r$r $S/td/L12.txt $S/td/g12.bin.r$r 1000 > $S/td/ev_g12_r$r.log 2>&1
done
