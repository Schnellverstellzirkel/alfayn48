#!/bin/bash
# blk2.sh (networks agent 2026-11-21, THEORY 9.47): two master choices for the block-state fine-tune. (a) d8 + d4 + A's arms + our sixth (no d3); (b) d8 only + A's arms + our sixth
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=1,2,3,4,5,6,7,8,9,10
OURS="/mnt/steamlibrary/g2048math/traces/blkopen5_c0.bin /mnt/steamlibrary/g2048math/traces/blkopen5_c1.bin /mnt/steamlibrary/g2048math/traces/blkforce_c0.bin /mnt/steamlibrary/g2048math/traces/blkforce_c1.bin /mnt/steamlibrary/g2048math/traces/r4_s30001.bin /mnt/steamlibrary/g2048math/traces/r4_s30002.bin m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin m:/mnt/steamlibrary/g2048math/tech_open/off0.trace"
for arm in a b; do
  if [ $arm = a ]; then F="$(ls /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin /mnt/steamlibrary/g2048math/macroxue/run/mx_d4_*.bin)"; else F="$(ls /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin)"; fi
  echo "== arm $arm"
  /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/blk2${arm}_f94.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 $F $OURS | grep -v "afterstates outside"
done
