#!/bin/bash
# label.sh IN OUT [flags]: the big network's 3-ply value of the board after every legal move, for the boards of IN with an 8192 or a 16384
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
IN=$1; OUT=$2; shift 2
target/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 1 3 --label $IN $OUT "$@" 2>&1 | grep -E "label|panick|rror" | cut -c1-300
