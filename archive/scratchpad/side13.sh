#!/bin/bash
# after the night test and the 31744 whole-player arm: the pruned rules again with the pruning keyed by path probability (build luck_c7)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/na16_B.log ]; do sleep 60; done
run() { T=$1; shift; sleep 25; while python3 runs/q.py status | grep -E "^  net_.* (20|22) GB, .*waits" > /dev/null; do sleep 20; done
  runs/qrun.sh net 2 4 -- bash $S/n31c7.sh $T "3 4 5" --lazy "$@" > $S/n31_$T.log 2>&1; }
run H0c
run Q5c --plyempty 0:5,1:5,2:5 --cprob 0.2
run P6c --plyempty 0:6,1:6 --cprob 0.2
run P5c --plyempty 0:5,1:5 --cprob 0.2
RAYON_NUM_THREADS=1 runs/qrun.sh net 1 4 -- bash $S/n31c7.sh P5c1 "3" --lazy --plyempty 0:5,1:5 --cprob 0.2 > $S/n31_P5c1.log 2>&1
