#!/bin/bash
# m30.sh AHEAD GAMES BINARY...: instructions, cycles, L1 misses and user time of version 30
A=$1; N=$2; shift 2
for B in "$@"; do perf stat -e instructions,cycles,L1-dcache-load-misses,task-clock -x, -o /tmp/claude-1000/m30.perf $B $N 9 --v 30 --ahead $A --no4 2 > /tmp/claude-1000/m30_$(basename $B).out 2>&1; printf "%-14s ahead %s: " $(basename $B) $A; awk -F, '/instr|cycles|L1|task/{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/m30.perf; md5sum < /tmp/claude-1000/m30_$(basename $B).out | cut -c1-8; done
