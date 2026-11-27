#!/bin/bash
# networks agent 2026-11-26 06:15: the rest of the chain at --gpu 1500 (coordinator: k1 held 1,312 MiB against 1,150), then the won control w0
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; cd /home/amipo/workspace/Glass-of-water/g2048

for k in k2 k3 k5 k10 k4 k6 k7 k8 k9 w0; do
  runs/qrun.sh net 1 6 --gpu 1500 --gshared f94:5800 --shared f94:6 --value 66 --est 2400 -- $S/dvs/roll.sh $k 91001 > $S/dvs/roll_$k.log 2>&1
done
