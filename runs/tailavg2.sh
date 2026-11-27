#!/bin/bash
# Average the K newest saves of a running trainer (the slots of runs/collect.sh) and score the average and the newest
# single save at 1-ply from a pool (MATH.md Measurement 78).
# Usage: tailavg2.sh NAME LABEL STAGES POOL GAMES AFTER K
#   waits until collect.sh has logged AFTER saves, then takes the K newest slots (K at most the slots of collect.sh).
#   Output: nets/NAME_LABEL_avgK.bin (the copy of the newest save is removed after its score), tags LABEL_avgK and LABEL_one in eval/gpu_eval.txt.
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math
NAME=$1; LABEL=$2; ST=$3; P=$4; G=$5; AFTER=$6; K=$7
Q=runs/geq.sh; [ "$ST" = 3 ] && Q=runs/geq3.sh
until [ "$(wc -l < runs/collect_$NAME.log 2>/dev/null || echo 0)" -ge $AFTER ]; do sleep 30; done
sleep 20
ins=$(ls -t $N/nets/${NAME}_tail_*.bin | head -n $K)
python3 runs/avgnets.py $N/nets/${NAME}_${LABEL}_avg$K.bin $ins > /dev/null
cp $(echo "$ins" | head -n 1) $N/nets/${NAME}_${LABEL}_one.bin
$Q ${LABEL}_avg$K $N/nets/${NAME}_${LABEL}_avg$K.bin 1 $G --pool $P --stopwin > /dev/null
$Q ${LABEL}_one $N/nets/${NAME}_${LABEL}_one.bin 1 $G --pool $P --stopwin > /dev/null
rm -f $N/nets/${NAME}_${LABEL}_one.bin   # its own copy of a slot, only needed for the score (disk space)
grep "^gpu_eval ${LABEL}_avg$K \|^gpu_eval ${LABEL}_one " eval/gpu_eval.txt | cut -c1-60,120-260
