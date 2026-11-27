#!/bin/bash
# after the --tend read: base traces for the techniques agent, f94 rung 3 from an empty board, 1,000 games, seed 3, on the flight
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "^tend in the whole player" $S/net_eval.txt; do sleep 20; done
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 $S/luck_flight /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1000 3 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256 --losses --trace $S/tech_trace_empty_s3.bin --tracex > $S/tech_trace_empty_s3.out 2>&1
echo "trace done $(date +%H:%M)" >> $S/tracedone.txt
