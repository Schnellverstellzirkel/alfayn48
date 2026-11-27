#!/bin/bash
# data agent 2026-11-23: value kernel on the rung 3 node dump, file order against the sector layout (repr_wperm), same bits
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader
WL_REGS=64,96,128 /usr/bin/time -f "%e s %M KB" target/release/repr_wlbench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/nodes.dump 4 7
nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader
