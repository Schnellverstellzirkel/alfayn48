#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/tab_T0.log ] && [ -s $S/tab_T8.log ]; do sleep 20; done
runs/qrun.sh net 4 1 -- bash $S/td/rdp.sh p14_e20_r6 500 77 $(cat $S/td/BE20.txt) --ltab $S/td/e20_r6_f.bin --pool $S/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_e20_r6.log 2>&1
runs/qrun.sh net 4 1 -- bash $S/td/rdp.sh full_e20_r6 500 77 $(cat $S/td/BE20.txt) --ltab $S/td/e20_r6_f.bin > $S/td/rdp_full_e20_r6.log 2>&1
F="$(cat $S/TABF.txt)"
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T2 "3 4" 3686 --tabask 200 $F > $S/tab_T2.log 2>&1 &
runs/qrun.sh net 2 8 --membound -- bash $S/tab.sh T05 "3 4" 3686 --tabask 50 $F > $S/tab_T05.log 2>&1
wait
