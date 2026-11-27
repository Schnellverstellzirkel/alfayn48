#!/bin/bash
# fjref.sh: CPU references (no card) of the techniques agent's three flight runs: 32 games, seed 3, empty board, live target_speed luck (v20);
# their first 32 games on the flight must give the same bytes
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for arm in fbase ffz ffzp1; do case $arm in fbase) X="";; ffz) X="--tfreeze 7:4:0:4:99999999:128";; ffzp1) X="--tfreeze 7:4:0:4:99999999:128 --tfplus 1";; esac
  /usr/bin/time -f "$arm cpu: %e s wall, %U s user" target_speed/release/luck $M/nets/j11_ema_f94.bin 8x6 32 3 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold $X --out $N/fjref_$arm.out > $N/fjref_$arm.log 2>&1
  tail -1 $N/fjref_$arm.log | cut -c1-140; done
