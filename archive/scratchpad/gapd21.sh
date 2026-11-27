#!/bin/bash
# at d21's next save: stop the trainer, give the GPU for 15 minutes, resume from that save with the time left
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
JOB=$(python3 runs/q.py status | grep -E "^  net_.*GPU: declared 5400" | awk '{print $1}' | head -1)
t0=$(stat -c %Y weights/d21.bin)
until [ $(stat -c %Y weights/d21.bin) != $t0 ]; do sleep 10; done
sleep 45; until [ $(( $(date +%s) - $(stat -c %Y weights/d21.bin) )) -ge 30 ]; do sleep 10; done
el=$(tail -1 runs/d21.log | cut -d, -f1)
python3 runs/q.py cancel $JOB
while pgrep -f "train_gpu d21" >/dev/null; do sleep 5; done
until=$(date -d '+15 min' +%H:%M)
echo "- Networks agent $(date +%H:%M): GPU free until $until (d21 stopped right after its save, about $el s of 10800 done; it resumes from that save at $until)." >> JOURNAL.md
sleep 900
left=$(( 10800 - el )); [ $left -lt 600 ] && left=600
until [ $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) -ge 5700 ]; do sleep 20; done
nohup runs/qrun.sh net 1 8 --gpu 5400 -- /bin/bash runs/joint.sh d21 11 24576,28672,30720,31744,32256,32512,32768 3 5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 2044 0.000015625 $left $M/pools/r3trace_32768.bin ATOMIC=1 G2048_SROUND=1 G2048_SAVE_EVERY=900 > $S/d21_q2.log 2>&1 &
sleep 120
while pgrep -f "bash $S/d21watch.sh" >/dev/null; do sleep 30; done
nohup bash $S/d21watch.sh > /dev/null 2>&1 &
echo "- Networks agent $(date +%H:%M): d21 resumed from its save for $left s more." >> JOURNAL.md
