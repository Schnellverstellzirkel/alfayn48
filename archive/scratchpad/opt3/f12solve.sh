#!/bin/bash
# data agent 2026-11-25: reach-restricted free12 solve by rounds from 562 of our free12 arrivals (1 in 10), floor 2^-26: V_L (exit 0) and V_U (exit 1) at the roots against our stage win 0.8164
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
CLOS_FLOOR=26 FREE_ROUNDS=4 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin 100000
