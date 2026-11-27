#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/all5_s4.log ]; do sleep 20; done
cp $S/td/all5_s4.bin $S/td/all5_s4_r4.bin
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh all5_r4 2000 77 3 --v 31 --ltab $S/td/all5_s4_r4.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 > $S/td/rd_all5_r4.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh all5_r4_a4 500 77 4 --v 31 --ltab $S/td/all5_s4_r4.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 > $S/td/rd_all5_r4_a4.log 2>&1
