#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/n31_S4x10.log ]; do sleep 20; done
run() { T=$1; shift; sleep 25; while python3 runs/q.py status | grep -E "^  net_.* (20|22) GB, .*waits" > /dev/null; do sleep 20; done
  runs/qrun.sh net 2 4 -- bash $S/n31s3.sh $T "3 4 5" --lazy "$@" > $S/n31_$T.log 2>&1; }
run S4g --survive 4 --seps 0.02 --sgap 6400 --slog $S/n31_S4g_slog_SEED.txt
run Sk4 --survive 4 --skeep --seps 0.02 --slog $S/n31_Sk4_slog_SEED.txt
run Sk4g --survive 4 --skeep --seps 0.02 --sgap 6400
run Sk4x10 --survive 4 --skeep --seps 0.1
run S6g --survive 6 --seps 0.02 --sgap 6400
