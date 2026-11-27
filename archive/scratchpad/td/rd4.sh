#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsps_a4 2000 77 4 --v 31 --ltab $S/td/lsps.bin --lstages 11,12,13 > $S/td/rd_lsps_a4.log 2>&1
