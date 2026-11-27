#!/bin/bash
# the player's search scores (rung 4: --plyempty 0:6,1:6,2:5 --cprob 0.05, depth 4, table rule of player.conf) of every board in score.txt
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TTBITS=14 G2048_LCBITS=16
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck_feed /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 0 4 --fold --plyempty 0:6,1:6,2:5 --cprob 0.05 --scorecut --score $D/${1:-score.txt} > $D/${2:-scores.txt} 2> $D/score.err
echo "exit $?"
