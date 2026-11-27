#!/bin/bash
# waits for the two running fine-tune runs, then the rest of the fine-tune runs, then the objective runs
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
while pgrep -x tdmini_v4 > /dev/null; do sleep 2; done
xargs -P 2 -L 1 $O/ft/job.sh < $O/ft/jobs2.txt
touch $O/ft/DONE
xargs -P 2 -L 1 $O/obj/job.sh < $O/obj/jobs.txt
touch $O/obj/DONE
