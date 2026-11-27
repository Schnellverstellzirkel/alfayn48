#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/usr/bin/time -f "cpu %U s wall %e s" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck3 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1000 3 5 --plyempty 0:6,1:6,2:6 --cprob 0.05 --fold --losses --tfreeze 7:4:0:4:99999999:128 --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/efzrel5_s3.out > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/efzrel5_s3.log 2>&1
