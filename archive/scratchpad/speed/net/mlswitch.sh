#!/bin/bash
# mlswitch.sh: when the running mlpair.sh slot has finished base and l03 of seed 34003, stop it (its next arms are closed after R1)
# and queue the R2 slot of mlpair2.sh. Kills only the descendants of mlpair.sh PID 1292606, by PID.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until [ -s $N/mle_l03_34003.out ] || ! kill -0 1292606 2>/dev/null; do sleep 20; done
tree() { local p; for p in $(pgrep -P $1); do tree $p; echo $p; done; }
if kill -0 1292606 2>/dev/null; then P="$(tree 1292606) 1292606"; echo "stopping mlpair.sh at $(date +%H:%M): $(echo $P | wc -w) processes"; kill $P 2>/dev/null; sleep 10; for p in $P; do kill -0 $p 2>/dev/null && kill -9 $p; done; fi
rm -f $N/mle_*_34003.out.part
cd /home/amipo/workspace/Glass-of-water/g2048; until ! kill -0 438582 2>/dev/null; do sleep 5; done
setsid nohup runs/sched/slot.sh speed 14400 $N/mlpair2.sh 56 > $N/mlpair2_slot.log 2>&1 < /dev/null &
echo "mlpair2 slot queued at $(date +%H:%M)"
