#!/bin/bash
# judge.sh BIN IN OUT PLY CPROB [PLYEMPTY]: --score with the cut (the strong judge or rung 3)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
PE=""; [ -n "$6" ] && PE="--plyempty $6"
/usr/bin/time -f "cpu %U s wall %e s maxrss %M kB" $1 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 7 $4 $PE --cprob $5 --fold --scorecut --score $2 > $3 2> $3.err
tail -1 $3.err
