#!/bin/bash
# data agent 2026-11-25: repr_freesolve3 (merged state plays its heaviest real board; probes; extra roots) from 562 of our free12 arrivals at 2^-26,
# 4 rounds with the bounded RTDP growth (lambda 1/16), cap 80M states; probes = tech A's 24 parting afterstates, extra roots = their 12 boards
# (every move at full weight). Root V_L against our real stage win from these games, 0.8096; round 0 against repr_freeclos (50.35M, under the floor 0.169).
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/split/parting_after.txt FREE_EXTRA=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/parting_boards.bin CLOS_FLOOR=26 FREE_LAMBDA=0.0625 FREE_ROUNDS=4 FREE_RMAX=80000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin 100000
