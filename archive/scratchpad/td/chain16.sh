#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/ft_Tx.log ]; do sleep 20; done
runs/qrun.sh net 2 2 -- bash $S/td/expG.sh big --big L5@3,P5@3 > $S/td/expG_big.log 2>&1
