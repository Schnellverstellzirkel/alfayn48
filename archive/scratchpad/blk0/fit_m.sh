#!/bin/bash
# blk0 (networks agent 2026-11-23, coordinator 07:10: a block-playing network from the first move is the one shape lever).
# blk0m (margin arm, G2048_TDMARGIN) = blk0b recipe: f94 fine-tuned by TD(0) on ALL tables (0 to 10) from the first move, on macroxue d8 games (the master, 78.44% from empty,
# plays the 2x2 block) plus one file of our own rung-4 games (about a third of the data; THEORY 9.47 says a sixth is enough).
# Held out: d8 n90001 and our r4_s30003. 3 passes, eta 0.01, points target (the search needs the points scale).
export G2048_TDMARGIN=${G2048_TDMARGIN:-1000} G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10 G2048_TDCOW=1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/mnt/steamlibrary/g2048math/traces; M=/mnt/steamlibrary/g2048math/macroxue/run
F="$(ls $M/mx_d8_*.bin | grep -v n90001)"
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $S/blk0/blk0m_f94.bin --tables 0,1,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --eta 0.01 --epochs 3 --mcbias $F $T/r4_s30001.bin m:$M/mx_d8_n90001.bin m:$T/r4_s30003.bin 2>&1 | grep -v "afterstates outside"
echo "fit done $(date +%H:%M)"
