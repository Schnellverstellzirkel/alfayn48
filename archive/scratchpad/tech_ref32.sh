#!/bin/bash
# techniques agent: CPU reference of the freeze form for the speed agent's flight port (32 games from an empty board, seed 3)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck_ref /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 32 3 5 --plyempty 0:6,1:6,2:6 --cprob 0.05 --fold --tfreeze 7:4:0:4:99999999:128 --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/ref32_fzrel5.out > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/ref32_fzrel5.log 2>&1
