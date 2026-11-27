#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/expS9.log ]; do sleep 20; done
python3 $S/td/unfold.py $S/td/g9.bin $S/td/g9c_raw.bin 9
runs/qrun.sh net 2 3 --smt -- bash $S/td/expS9c.sh 3000000 6 > $S/td/expS9c.log 2>&1
