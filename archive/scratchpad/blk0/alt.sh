#!/bin/bash
# networks agent 2026-11-23 08:05: direct test of the trajectory-TD mechanism (coordinator). Rebuild blk0b, then tdalt on held-out
# d8 n90001 and our r4_s30003, for f94 and blk0b: the share of boards where the played move is the 1-ply argmax, and the gap played - best unplayed.
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/mnt/steamlibrary/g2048math/traces; M=/mnt/steamlibrary/g2048math/macroxue/run; A=/mnt/steamlibrary/g2048math/tgt_net/release/tdalt
[ -s $S/blk0/blk0b_f94.bin ] || bash $S/blk0/fit.sh > $S/blk0/fit_b2.txt 2>&1
for src in d8:$M/mx_d8_n90001.bin r4:$T/r4_s30003.bin; do
  echo "== held-out ${src%%:*}"
  $A /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 ${src#*:} | grep "all\|table  0\|table  2\|table  5"
  G2048_NETSHARE=0 $A $S/blk0/blk0b_f94.bin 8x6 ${src#*:} | grep "all\|table  0\|table  2\|table  5"
done
