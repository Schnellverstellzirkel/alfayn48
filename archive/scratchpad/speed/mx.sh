#!/bin/bash
# mx.sh LABEL GAMES "ARGS" BINARY...: instructions, cycles, L1 misses, CPU time and output hash of rails runs
L=$1; N=$2; A=$3; shift 3
for B in "$@"; do perf stat -e instructions,cycles,L1-dcache-load-misses,task-clock -x, -o /tmp/claude-1000/mx.perf $B $N 9 $A > /tmp/claude-1000/mx_$(basename $B).out 2>&1; printf "%-12s %s: " $(basename $B) "$L"; awk -F, '/instr|cycles|L1|task/{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/mx.perf; echo "$(md5sum < /tmp/claude-1000/mx_$(basename $B).out | cut -c1-8) $(grep -a -o 'mean length [0-9]* moves' /tmp/claude-1000/mx_$(basename $B).out)"; done
