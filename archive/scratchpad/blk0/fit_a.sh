#!/bin/bash
# blk0a (networks agent 2026-11-23 07:25): blk0b collapsed at its screen (38 of 200, 114 games dead before 16384, block share 5.8%).
# Likely cause: 857 d8 games cover few table-0 weights; TD lowered the visited ones (table 0 mean value 304k -> 283k) while
# unvisited ones kept f94's level, so the search walks to untrained boards. blk0a adds about 1.8 GB of d4 macroxue games (files
# finished over an hour ago, $S/blk0/d4list.txt) for coverage; d4 also plays the 2x2 block (holds it 71%). Same held-out files.
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10 G2048_TDCOW=1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/mnt/steamlibrary/g2048math/traces; M=/mnt/steamlibrary/g2048math/macroxue/run
F="$(ls $M/mx_d8_n*.bin | grep -v n90001 | while read f; do [ $(( $(date +%s) - $(stat -c %Y $f) )) -gt 3600 ] && echo $f; done) $(cat $S/blk0/d4list.txt)"
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $S/blk0/blk0a_f94.bin --tables 0,1,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --eta 0.01 --epochs 3 $F $T/r4_s30001.bin m:$M/mx_d8_n90001.bin m:$T/r4_s30003.bin 2>&1 | grep -v "afterstates outside\|mcbias"
echo "fit done $(date +%H:%M)"
