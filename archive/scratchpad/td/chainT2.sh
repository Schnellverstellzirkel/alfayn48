#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 3 --gpu 1500 -- bash "$@"; }
q $S/td/gte8.sh m8_e40 $S/td/LE40.txt 0 1 $S/td/e40_raw.bin $S/td/pool_e30.bin > $S/td/gte_m8_e40.log 2>&1
q $S/td/gte.sh m_e40 $S/td/LE40.txt 0 1 $S/td/e40_raw.bin $S/td/pool_e30.bin > $S/td/gte_m_e40.log 2>&1
