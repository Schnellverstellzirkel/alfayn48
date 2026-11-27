#!/bin/bash
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
while pgrep -x tdmini_v1 > /dev/null; do sleep 2; done
xargs -P 2 -L 1 $O/job.sh < $O/jobs2.txt
