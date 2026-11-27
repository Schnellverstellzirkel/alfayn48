#!/bin/bash
# data agent 2026-11-24: st14 closure on st14pool with list min $1, beam K $2, roots $3, chain dump dir:x $4 (optional)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; T=/mnt/steamlibrary/g2048math/techA/gapfam
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
env CLOS_SCAP=16896 CLOS_DUPW=10 ${4:+CLOS_CHAIN=$4} /usr/bin/time -f "%e s %M KB" target/release/repr_closurest $T/st14pool.bin $3 6 14 80 12288 $1 $2
