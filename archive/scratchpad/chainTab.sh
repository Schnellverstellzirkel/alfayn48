#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_full_e16_r6.log ]; do sleep 20; done
F="$(cat $S/TABF.txt)"
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T0 "3 4" 3686 > $S/tab_T0.log 2>&1 &
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T32 "3 4" 3686 --tabask 3200 $F > $S/tab_T32.log 2>&1
wait
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T8 "3 4" 3686 --tabask 800 $F > $S/tab_T8.log 2>&1 &
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T64 "3 4" 3686 --tabask 6400 $F > $S/tab_T64.log 2>&1
wait
runs/qrun.sh net 4 8 --membound -- bash $S/tab.sh T128 "3 4" 3686 --tabask 12800 $F > $S/tab_T128.log 2>&1
