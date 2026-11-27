#!/bin/bash
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=all
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pairs_out.bin --tables 0,1,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --epochs 0 --pairs /mnt/steamlibrary/g2048math/traces/r4_s3000[1-4].bin | grep -v "afterstates outside"

/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /dev/null --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --epochs 0 --pairs $(for f in /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin; do echo b:$f; done) | grep -v "afterstates outside"
echo "== d8 dry run above"
