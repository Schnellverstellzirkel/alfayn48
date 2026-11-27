#!/bin/bash
# fq.sh LOG CMD..: one flight run through the planner; waits for the GPU's memory to be free, and runs again if the run died at its start (another flight job took the GPU first)
cd /home/amipo/workspace/Glass-of-water/g2048
L=$1; shift
for try in 1 2 3 4 5 6 7 8 9 10 11 12; do
  until [ ! -e /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap ]; do sleep 15; done
  until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 15; done
  runs/qrun.sh net 2 ${FQGB:-9} --gpu 6800 --shared f94:6 -- "$@" > $L 2>&1
  grep -q "Aborted\|no arrival board" $L || break
  sleep $(( 20 + RANDOM % 40 ))
done
