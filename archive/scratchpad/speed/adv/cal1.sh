#!/bin/bash
# architecture agent 2026-11-26: x19x calibration records on uni6x's window (30720 to 31743) of the traced live games from empty
# (bases of seeds 1, 2, 3, 12,000 games), every legal move's afterstate with its class (inside, list exit, cap exit, target).
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv; M=/mnt/steamlibrary/g2048math; T=$M/traces/base
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/usr/bin/time -f "archcal %e s %M KB" $A/archcal trace $M/nets/x19x_ema.bin 8x6 $M/blkz/uni6x $M/u6log/cal/x19x_uni6x.rec 30720 31744 -- $T/c_a81d905e0877_empty_4000_1.tr $T/c_a81d905e0877_empty_4000_2.tr $T/c_a81d905e0877_empty_4000_3.tr
