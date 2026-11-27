#!/bin/bash
# b30.sh BINARY GAMES AHEAD [perf]: version 30 at AHEAD tiles with --no4 2, seed 9
B=$1; N=$2; A=$3
if [ "$4" = perf ]; then perf stat -e instructions,cycles,L1-dcache-load-misses,cache-misses,branch-misses -x, -o /tmp/claude-1000/b30.perf $B $N 9 --v 30 --ahead $A --no4 2 > /tmp/claude-1000/b30.out 2>&1; awk -F, '{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/b30.perf; echo
else /usr/bin/time -f "%e s wall, %U s user" $B $N 9 --v 30 --ahead $A --no4 2 2>&1 | tail -2 | cut -c1-200; fi
