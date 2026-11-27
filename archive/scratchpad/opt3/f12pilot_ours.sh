#!/bin/bash
# data agent 2026-11-25: free12 reach pilots from our 5,614 r4 free12 entries, 1 in 19 (296): every legal move (floor 2^-20, 2^-24), and f94 greedy (floor 2^-30)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
for x in "all 20" "all 24" "net 30" "neteps:20 26"; do set -- $x; echo "== rule $1 floor 2^-$2"; env CLOS_SAMPLE=19 FREE_RULE=$1 CLOS_FLOOR=$2 timeout 1500 /usr/bin/time -f "%e s %M KB" target/release/repr_freeclos /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/rec_free12.bin 100000; done
