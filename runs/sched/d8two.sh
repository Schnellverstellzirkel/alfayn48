#!/bin/bash
# runs/sched/d8two.sh DEPTH SEED_A SEED_B GAMES TAG_A TAG_B [RSS_GB]   (scheduling agent, 2026-11-21)
# Two d8 game series in one filler job, one per thread of its core (the coordinator's decision of 14:09, from the pair
# test: each game runs at 0.68 of its alone speed, so a core gives 1.36 times the games, 9.24 an hour against 6.76).
# Each series is the macroxue play.sh with its own seed and tag, so its trace and memory files are as before. The kernel
# puts one game on each of the job's two threads; the planner may move the job to other cores (pause and resume).
# Submit:  runs/qrun.sh tech 1 4 --filler -- runs/sched/d8two.sh 8 55001 56001 60 n55001 n56001 1.5
#   (1 core = 2 threads, 4 GB = two games of 2 GB each, so not a heavy job; never --yield: a stop loses hours of games)
# Exit code: 0 when both series exit 0, else the first non-zero code.
PLAY=${D8_PLAY:-/mnt/steamlibrary/g2048math/macroxue/play.sh}   # D8_PLAY: a stand-in, for tests
[ $# -ge 6 ] || { sed -n '2,9p' "$0"; exit 2; }
D=$1; SA=$2; SB=$3; N=$4; TA=$5; TB=$6; R=${7:-1.5}
bash "$PLAY" $D $SA $N $TA $R & PA=$!
bash "$PLAY" $D $SB $N $TB $R & PB=$!
wait $PA; EA=$?; wait $PB; EB=$?
echo "d8two: series $TA exit $EA, series $TB exit $EB"
[ $EA -ne 0 ] && exit $EA; exit $EB
