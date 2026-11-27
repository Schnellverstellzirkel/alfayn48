#!/bin/bash
# data agent 2026-11-24: weighted closure of the st14 image stage (techA families_12288 list: G 6, target 14, hcap 80, smin 12288, min 5)
# list from st14pool.bin (images + stage play, --min 300), roots all 1,581,415 band-root images, f94 greedy moves, beam K per layer. Measured at K 16384 on 2,000 roots: 0.76 GB, 1.6 us a board.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; T=/mnt/steamlibrary/g2048math/techA/gapfam
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
CLOS_SCAP=16896 CLOS_DUPW=10 /usr/bin/time -f "%e s %M KB" target/release/repr_closurest $T/st14pool.bin $S/st14_roots_perm.bin 6 14 80 12288 300 $1
