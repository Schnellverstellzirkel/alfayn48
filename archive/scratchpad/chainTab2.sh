#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
F="$(cat $S/TABF.txt)"
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T8 "3 4" 3686 --tabask 800 $F > $S/tab_T8.log 2>&1
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T2 "3 4" 3686 --tabask 200 $F > $S/tab_T2.log 2>&1
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T05 "3 4" 3686 --tabask 50 $F > $S/tab_T05.log 2>&1
