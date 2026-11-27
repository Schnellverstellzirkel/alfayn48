#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_gbig_r1.log ]; do sleep 20; done
runs/qrun.sh net 2 3 -- bash $S/td/expG.sh big5 --big L5@3,P5@3,Y5@3,C5@3,N5@3 --layout $S/td/layout_big5.txt > $S/td/expG_big5.log 2>&1
runs/qrun.sh net 2 3 -- bash $S/td/expG.sh big6 --big L5@3,P5@3,R6@3 --layout $S/td/layout_big6.txt > $S/td/expG_big6.log 2>&1
runs/qrun.sh net 2 3 -- bash $S/td/expS2.sh base > $S/td/expS2_base.log 2>&1
runs/qrun.sh net 2 3 -- bash $S/td/expS2.sh big --big L5@2,P5@2 --layout $S/td/layout_s2big.txt > $S/td/expS2_big.log 2>&1
