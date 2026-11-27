#!/bin/bash
# t8w (networks agent 2026-11-23 02:45): table 8 alone (band 32256-32512), where f94's order at one tile sum runs against the win
# (slope -0.063). Started flat at the win share, then Monte Carlo win passes, on the points scale of the neighbours: C = 1.8e6 points
# per win (tables 7 and 9 trade 0.54 to 0.56 of 1e6 per point). Data: our own r4 and r3 games, held out r4_s30003. Then one offset on
# table 8 so its mean on the records equals f94's (the band seams are tile sums, but spawns can straddle them).
set -e
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TDWIN=1800000 G2048_TDWINMC=1 G2048_TDWINAFF=1 G2048_TDCOW=1 G2048_TDLOAD=1,2,3,4,5,6,7,8,9,10
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/t8w_raw.bin --tables 8 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 $(ls /mnt/steamlibrary/g2048math/traces/r4_s300*.bin /mnt/steamlibrary/g2048math/traces/r3_s300*.bin | grep -v s30003) m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin | grep -v "afterstates outside\|mcbias" | tee /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t0/t8fit.txt
