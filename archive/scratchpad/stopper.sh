#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
A=$(for p in 1223347 1223348; do ps -o args= -p $p | grep -q 'tab7.sh W32n ' && echo net_1119_022742_$p; done)
B=$(for p in 1223347 1223348; do ps -o args= -p $p | grep -q 'tab7.sh W32nb ' && echo net_1119_022742_$p; done)
( until [ -s $S/tw_W32nb_3.out ]; do sleep 10; done; sleep 20; cp runs/q/out_$B.txt $S/tw_W32nb_part.log; python3 runs/q.py cancel $B ) &
( until [ -s $S/tw_W32n_4.out ]; do sleep 10; done; sleep 20; cp runs/q/out_$A.txt $S/tw_W32n_part.log; python3 runs/q.py cancel $A ) &
wait
