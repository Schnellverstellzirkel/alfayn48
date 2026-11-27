#!/bin/bash
# mlgo.sh: when mlchk.sh ends with every check passed, queue the card slot for mlpair.sh
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until grep -q "L=0.1 changed\|L=0.1 changes" $N/mlchk.log 2>/dev/null; do sleep 30; done
if grep -q "DIFFERENT" $N/mlchk.log; then echo "mlchk failed, no slot"; exit 1; fi
cd /home/amipo/workspace/Glass-of-water/g2048; setsid nohup runs/sched/slot.sh speed 14400 $N/mlpair.sh 56 > $N/mlpair_slot.log 2>&1 < /dev/null &
echo "mlpair slot queued at $(date +%H:%M)"
