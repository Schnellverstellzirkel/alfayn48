#!/bin/bash
# Like tailavg2.sh, scored from an empty board at 1-ply (for the first-stage training of runs/early.sh): the average of
# the K newest saves of a running trainer (the slots of runs/collect.sh) and the newest single save.
# Usage: tailavg3.sh NAME LABEL GAMES AFTER K
#   waits until collect.sh has logged AFTER saves. Output: nets/NAME_LABEL_avgK.bin and nets/NAME_LABEL_one.bin,
#   tags LABEL_avgK and LABEL_one in eval/gpu_eval.txt.
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math
NAME=$1; LABEL=$2; G=$3; AFTER=$4; K=$5
until [ "$(wc -l < runs/collect_$NAME.log 2>/dev/null || echo 0)" -ge $AFTER ]; do sleep 30; done
sleep 20
ins=$(ls -t $N/nets/${NAME}_tail_*.bin | head -n $K)
python3 runs/avgnets.py $N/nets/${NAME}_${LABEL}_avg$K.bin $ins > /dev/null
cp $(echo "$ins" | head -n 1) $N/nets/${NAME}_${LABEL}_one.bin
runs/geq.sh ${LABEL}_avg$K $N/nets/${NAME}_${LABEL}_avg$K.bin 1 $G > /dev/null
runs/geq.sh ${LABEL}_one $N/nets/${NAME}_${LABEL}_one.bin 1 $G > /dev/null
grep "^gpu_eval ${LABEL}_avg$K \|^gpu_eval ${LABEL}_one " eval/gpu_eval.txt | cut -c1-40,150-330
