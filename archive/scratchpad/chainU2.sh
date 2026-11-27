#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_e40r_r6.log ]; do sleep 20; done
runs/qrun.sh net 2 8 --membound -- bash $S/tab7.sh Wlt1 "3" 3686 --tabplay --tabfrom 31744 $(cat $S/TABFlt1.txt) > $S/tw_Wlt1.log 2>&1
