#!/bin/bash
# Average the last K saves of a running trainer (runs/collect.sh) and score the average and the newest single save on
# the pool at 1-ply. A gain of the average says a lower rate still has something to give (MATH.md Measurement 70).
# Usage: tailavg.sh NAME K1 [K2 ...]   (K at most the number of slots of collect.sh)
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin
NAME=$1; shift
for K in "$@"; do
  until [ "$(wc -l < runs/collect_$NAME.log 2>/dev/null || echo 0)" -ge $K ]; do sleep 30; done
  sleep 15
  ins=""; for i in $(seq 0 $((K - 1))); do ins="$ins $N/nets/${NAME}_tail_$i.bin"; done
  python3 runs/avgnets.py $N/nets/${NAME}_tailavg$K.bin $ins > /dev/null
  cp $N/nets/${NAME}_tail_$((K - 1)).bin $N/nets/${NAME}_tailone$K.bin
  runs/geq.sh pool1_${NAME}_tailavg$K $N/nets/${NAME}_tailavg$K.bin 1 13969 --pool $P --stopwin > /dev/null
  runs/geq.sh pool1_${NAME}_tailone$K $N/nets/${NAME}_tailone$K.bin 1 13969 --pool $P --stopwin > /dev/null
  grep "pool1_${NAME}_tailavg$K \|pool1_${NAME}_tailone$K " eval/gpu_eval.txt | cut -c1-60,120-260
done
