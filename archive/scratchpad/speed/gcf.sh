#!/bin/bash
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gpucheck_f $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin "$@" 2>&1 | grep -v "warning\|\^\|^ *float\|^ *$\|pragma" | cut -c1-420 | tail -6
