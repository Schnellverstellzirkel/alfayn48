#!/bin/bash
# deadgo.sh: when deadchk.sh ends with every check passed, queue the card slot for deadpair.sh
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until grep -q "C=1e5 changed\|C=1e5 changes" $N/deadchk.log 2>/dev/null; do sleep 30; done
if grep -q "DIFFERENT" $N/deadchk.log; then echo "deadchk failed, no slot"; exit 1; fi
cd /home/amipo/workspace/Glass-of-water/g2048; setsid nohup runs/sched/slot.sh speed 14400 $N/deadpair.sh 55 > /dev/null 2>&1 < /dev/null &
echo "deadpair slot queued at $(date +%H:%M)"
