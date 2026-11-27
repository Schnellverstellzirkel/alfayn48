#!/bin/bash
# mproxy.sh: CPU proxy of the value kernel against the request size, on the saved node dump (rung 3, 2026-11-20)
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
WARM=1 /usr/bin/time -f "%e s wall %M KB" $N/mergeproxy /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/nodes.dump
