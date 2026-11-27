#!/bin/bash
# data agent 2026-11-24: weighted uni8q closure from many arrivals (our32512, disjoint from arr31744_ours), weight floor 2^-F
# args: SAMPLE N FLOOR TAG [dump|nodump] [POOL]
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-1} G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_FREE=net CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
D=""; [ "$5" = dump ] && D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/slope/closm_$4_adv.bin
echo "== sample $1, $2 arrivals, floor 2^-$3"; env ${D:+CLOS_DUMP=$D} CLOS_OFFSET=${OFF:-0} CLOS_SAMPLE=$1 CLOS_FLOOR=$3 /usr/bin/time -f "%e s %M KB" target/release/repr_closurep /mnt/steamlibrary/g2048math/blkz/uni8q ${6:-/mnt/steamlibrary/g2048math/pools/our32512.bin} $2
