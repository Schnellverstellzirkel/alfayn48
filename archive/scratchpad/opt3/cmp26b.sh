#!/bin/bash
# data agent 2026-11-25: the same f94-greedy closure in repr_freeclos and repr_freesolve2 (562 roots, floor 2^-26): they agree at 2^-19 (57 roots) and 2^-24 (562 roots); at 2^-26 the old freeclos run gave 50.4M and freesolve2 passed 90M
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_RULE=net CLOS_FLOOR=26 /usr/bin/time -f "%e s %M KB" target/release/repr_freeclos /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin 100000 | grep -E "roots|outcome|largest|floor"
CLOS_FLOOR=26 FREE_ROUNDS=1 FREE_RMAX=110000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin 100000 | cut -c1-330
