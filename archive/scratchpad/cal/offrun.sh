#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; C=$S/cal
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 RAYON_NUM_THREADS=4
python3 $C/offprep.py $C || exit 1; V=$M/tgt_net/release/netv
for f in e o; do $V $M/nets/j11_ema_f94.bin 8x6 $C/x$f.bin $C/vf94_$f.bin || exit 1; done
for f in e o; do G2048_NETSHARE=0 $V $M/nets/x19x_ema.bin 8x6 $C/x$f.bin $C/vx19_$f.bin || exit 1; done
python3 $C/offcheck.py $C f94,x19
