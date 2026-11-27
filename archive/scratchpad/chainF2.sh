#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/tplay_count.log ]; do sleep 20; done
F="$(cat $S/TABF.txt)"
runs/qrun.sh net 1 8 --membound -- bash $S/tab.sh T05 "3" 3686 --tabask 50 $F > $S/tab_T05.log 2>&1 &
runs/qrun.sh net 1 8 --membound -- bash $S/tab.sh T005 "3" 3686 --tabask 5 $F > $S/tab_T005.log 2>&1 &
runs/qrun.sh net 2 1 -- bash $S/td/rdp.sh p14_e26y_r1 300 77 $(cat $S/td/BE26y.txt) --ltab $S/td/e26y_r1_f.bin --pool $S/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_e26y_r1.log 2>&1
wait
