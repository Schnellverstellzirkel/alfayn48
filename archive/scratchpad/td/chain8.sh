#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/train_7.log ]; do sleep 15; done
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsps7 2000 77 3 --v 31 --ltab $S/td/lsps7.bin --lstages 9,10,11,12,13,14 > $S/td/rd_lsps7.log 2>&1
runs/qrun.sh net 2 2 -- bash $S/td/screen.sh > $S/td/screen.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsds7 2000 77 3 --v 31 --ltab $S/td/lsds7.bin --lstages 9,10,11,12,13,14 > $S/td/rd_lsds7.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsds 2000 77 3 --v 31 --ltab $S/td/lsds.bin --lstages 11,12,13 > $S/td/rd_lsds.log 2>&1
