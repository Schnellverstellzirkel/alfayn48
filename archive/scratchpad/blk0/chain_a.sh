#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh net 2 14 --value 56 -- bash $S/blk0/fit_a.sh > $S/blk0/fit_a.txt 2>&1
grep -q "wrote" $S/blk0/fit_a.txt || { echo "fit failed"; tail -3 $S/blk0/fit_a.txt; exit 1; }
runs/qrun.sh net 2 12 --gpu 6800 --value 58 -- bash $S/blk0/screen_arm.sh blk0a > $S/blk0/screen_a.txt 2>&1
cat $S/blk0/screen_a.txt
