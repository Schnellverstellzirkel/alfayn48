#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/expG_big.log ]; do sleep 20; done
runs/qrun.sh net 2 2 -- bash $S/td/expG.sh base > $S/td/expG_base.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh gbig_r1_a3 1000 77 3 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ltab $S/td/g_big.bin.r1 > $S/td/rd_gbig_r1_a3.log 2>&1
