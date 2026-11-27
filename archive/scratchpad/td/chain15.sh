#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_e5_r2.log ]; do sleep 20; done
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh hyb_e5r2_hand 2000 77 3 --v 31 --ltab $S/td/hyb_e5r2_hand.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 > $S/td/rd_hyb_e5r2_hand.log 2>&1
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
runs/qrun.sh net 2 7 -- /usr/bin/time -f "f94 from empty: %e s wall, %U s user, %S s sys" $S/luck_c7 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 100 2026 3 --fold --out $S/f94_empty_100.out > $S/f94_empty_100.log 2>&1
runs/qrun.sh net 2 2 -- bash $S/td/expG.sh base > $S/td/expG_base.log 2>&1
