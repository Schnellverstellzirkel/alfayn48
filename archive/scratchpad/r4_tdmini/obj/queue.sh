#!/bin/bash
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
while pgrep -f "xargs -P 2 -L 1 $O/ft/job.sh" > /dev/null; do sleep 3; done
xargs -P 2 -L 1 $O/obj/job.sh < $O/obj/jobs.txt
