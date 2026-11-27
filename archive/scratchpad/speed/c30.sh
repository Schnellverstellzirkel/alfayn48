#!/bin/bash
# quick equality and speed of two rails binaries on version 30
R=$1; N=$2
for args in "48 9 --v 30 --ahead 3 --no4 2" "12 5 --v 30 --ahead 3" "48 6 --v 30 --ahead 2"; do
  $R $args > /tmp/claude-1000/c30_r.out 2>&1; $N $args > /tmp/claude-1000/c30_n.out 2>&1; cmp -s /tmp/claude-1000/c30_r.out /tmp/claude-1000/c30_n.out && echo "same: $args" || echo "DIFF: $args"; done
for B in $R $N; do perf stat -e instructions,cycles,L1-dcache-load-misses,branch-misses -x, -o /tmp/claude-1000/c30.perf $B 48 9 --v 30 --ahead 3 --no4 2 > /dev/null 2>&1; awk -F, '{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/c30.perf; echo; done
