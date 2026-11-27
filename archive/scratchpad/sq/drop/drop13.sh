#!/bin/bash
# search-drop on the live st13c table: share of stored states a 1-, 2-, 3-ply f94 search reproduces, bytes after the drop,
# and the same on the traced live visits (12,000 games from empty)
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_LOADFROM=23552 RAYON_NUM_THREADS=4
D=/mnt/steamlibrary/g2048math/tgt_lean/release/dropstat; M=/mnt/steamlibrary/g2048math/blk/${1:-st13c}; W=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
TR=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
echo "== traced live visits"; $D trace $M $W 1,2,3 -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr
for p in 1 2; do echo "== table, $p-ply, every 16th layer"; /usr/bin/time -f "%e s %M KB" $D $M $W $p 16 2>&1 | grep -v "^family"; done
echo "== table, 3-ply, every 16th layer, 1 stored state in 64"; /usr/bin/time -f "%e s %M KB" $D $M $W 3 16 --hash 64 2>&1 | grep -v "^family"
