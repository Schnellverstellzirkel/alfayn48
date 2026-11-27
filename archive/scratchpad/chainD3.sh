#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for s in 3 4 5; do
  runs/qrun.sh net 2 8 --membound -- bash $S/tfree.sh base $s 1000 > $S/tf_base_$s.log 2>&1
  runs/qrun.sh net 2 8 --membound -- bash $S/tfree.sh deep $s 1000 --plyempty 0:5,1:5,2:5 --cprob 0.2 > $S/tf_deep_$s.log 2>&1
done
