#!/bin/bash
# skips the two lowest-priority reruns (TC and eps 0.1) of queue 3 as soon as they start
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
while pgrep -f "xargs -P 2 -L 1 $O/job3.sh < /dev/null" > /dev/null || pgrep -f "xargs -P 2 -L 1 $O/job3.sh" > /dev/null; do
  pkill -f "tdmini_v2 train --start random --games 10 --init 1 --tc 1.0" 
  pkill -f "tdmini_v2 train --start row --games 10 --eps 0.1"
  sleep 1
  [ -f $O/r2_s2_T1_row.log ] && exit 0
done
