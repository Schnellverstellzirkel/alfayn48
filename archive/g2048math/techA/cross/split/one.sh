#!/bin/bash
# one.sh POOL FLOOR ROUNDS: repr_freesolve2 from one move's spawn children (data's f12solve3 settings otherwise)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
CLOS_FLOOR=$2 FREE_LAMBDA=0.0625 FREE_ROUNDS=$3 FREE_RMAX=30000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve2 $1 100000 | grep --line-buffered -v "  round"
