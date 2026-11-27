#!/bin/bash
# dlabel.sh EVERY OUT: rung-3 labels (4-ply, 5-ply at two or fewer empty cells, cprob 0.05) on every EVERY-th board of the trace
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/mnt/steamlibrary/g2048math/tgt_net/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 1 4 --label /mnt/steamlibrary/g2048math/distill/tr11.trace $2 --labmin 14 --labmax 14 --labevery $1 --plyempty 0:5,1:5,2:5 --cprob 0.05 2>&1 | tail -2
