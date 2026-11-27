#!/bin/bash
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10 G2048_TDCOW=1
M=/mnt/steamlibrary/g2048math/macroxue/run; T=/mnt/steamlibrary/g2048math/traces
for src in "d8 m:$M/mx_d8_n89001.bin" "d4 m:$(head -1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/blk0/d4list.txt)" "r4 m:$T/r4_s30003.bin"; do set -- $src; echo "== $1"
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /dev/null --tables 0,1,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --eta 0.01 --epochs 0 $2 2>&1 | grep "games,\|before\|table  0\|table  2\|table  5"
done
