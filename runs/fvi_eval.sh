#!/bin/bash
# Wait for the snapshots of a run and score them on the pool at 1-ply, the last one also at 2-ply.
# Usage: fvi_eval.sh NAME T1 [T2 ...]
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin
NAME=$1; shift
for t in "$@"; do
  until [ -f weights/${NAME}_t$t.bin ]; do sleep 20; done
  sleep 5
  runs/geq.sh pool1_${NAME}_t$t weights/${NAME}_t$t.bin 1 13969 --pool $P --stopwin > /dev/null
  grep "pool1_${NAME}_t$t " eval/gpu_eval.txt | tail -n 1 | cut -c1-60,120-260
done
runs/geq.sh pool2_${NAME}_t$t weights/${NAME}_t$t.bin 2 13969 --pool $P --stopwin > /dev/null
grep "pool2_${NAME}_t$t " eval/gpu_eval.txt | tail -n 1 | cut -c1-60,120-260
