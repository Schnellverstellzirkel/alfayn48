#!/bin/bash
# the five-shape table after its second round, read by rails at three tiles ahead on 2,000 games, as soon as round 2 is written and 2 cores are free
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ $(grep -c "^tdlines | after" runs/q/out_net_1118_052110_164550.txt 2>/dev/null || echo 0) -ge 2 ] || [ -s $S/td/all5_s4.log ]; do sleep 10; done
cp $S/td/all5_s4.bin $S/td/all5_s4_r2.bin
until [ -s $S/td/rd_lsds.log ]; do sleep 10; done
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh all5_r2 2000 77 3 --v 31 --ltab $S/td/all5_s4_r2.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 > $S/td/rd_all5_r2.log 2>&1
