#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/n31_Q6.log ]; do sleep 20; done
run() { T=$1; shift; runs/qrun.sh net 2 4 -- bash $S/n31h.sh $T "3 4 5" --lazy "$@" > $S/n31_$T.log 2>&1; }
run A52 --plyempty 0:5,1:5,2:5,3:5,4:5,5:5,6:5,7:5,8:5,9:5,10:5,11:5,12:5 --cprob 0.2
run A62 --plyempty 0:6,1:6,2:6,3:6,4:6,5:6,6:6,7:6,8:6,9:6,10:6,11:6,12:6 --cprob 0.2
run R5 --plyempty 0:5,1:5,2:5,3:5 --cprob 0.2
run P8 --plyempty 0:8,1:8 --cprob 0.2
run J5 --plyiter 6400,6400:1 --cprob 0.2
run Ga --plygap 6400:4 --cprob 0.2
