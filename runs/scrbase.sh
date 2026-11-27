#!/bin/bash
# P(32768) at 3-ply from the start of the last stage, the four large tiles in each layout (pools of runs/scrambletest.py).
# Usage: scrbase.sh WEIGHTS [GAMES]
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for l in row pairs pairsx column block cross random; do
  r=$(target/release/luck "$1" 8x6 "${2:-1024}" 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_$l.bin 2>&1 | tail -n 1 | grep -o "32768 [0-9.]*% +- [0-9.]*")
  echo "$l | $r"
done
