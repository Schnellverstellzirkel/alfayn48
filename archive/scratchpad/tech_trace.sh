#!/bin/bash
# techniques 2026-11-20: traces of the table-free player (f94, rung 3 at cprob 0.05) from the 31744 arrival boards, for the loss analysis
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/luck_flight /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 400 7 4 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pl_31744.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --losses --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_trace_31744.bin --tracex > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_trace_31744.out 2>&1
