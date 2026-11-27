#!/bin/bash
# techniques agent D: the 16384 frozen alone in its corner from tile sum 16384 to 24576, 1,000 games from empty, seed 3, flight v20 (paired with fbase_s3)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_d
/usr/bin/time -f "cpu %U s wall %e s" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck_flight20 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1000 3 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --gpuflight 256 --out $R/fcorner_s3.out --tfreeze 13:1:16384:1:24576 > $R/fcorner_s3.log 2>&1
grep "plain count\|tfreeze" $R/fcorner_s3.log
