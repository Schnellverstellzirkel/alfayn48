#!/bin/bash
# runs/sched/pair.sh 'COMMAND_A' 'COMMAND_B'   (scheduling agent, 2026-11-21)
# Two single-thread series in one planner job, one per thread of its core. A one-thread job alone leaves the second
# thread of its core idle. In the d8 pair test each series ran at 0.68 of its alone speed, so one core gave 1.36 times
# the work (runs/SCHED.md). Use it for work where total throughput matters, not for timing measurements.
# Submit:  runs/qrun.sh ROLE 1 RAM [flags] -- runs/sched/pair.sh 'cmd A ...' 'cmd B ...'
#   RAM covers both series. Each command runs through bash -c, so quotes, pipes and > redirects work inside it.
# Exit code: 0 when both exit 0, else the first non-zero code. Both outputs go to the job's output file unless redirected.
[ $# -eq 2 ] || { sed -n '2,8p' "$0"; exit 2; }
bash -c "$1" & PA=$!
bash -c "$2" & PB=$!
wait $PA; EA=$?; wait $PB; EB=$?
echo "pair: A exit $EA, B exit $EB"
[ $EA -ne 0 ] && exit $EA; exit $EB
