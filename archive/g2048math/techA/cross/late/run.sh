#!/bin/bash
# late/run.sh (tech A): data's round-0 free12 solve (repr_freesolve3, 562 pool roots f12_roots10.bin, floor 2^-26, no extras, f94
# ties to the least key, merged state keeps its heaviest board) with FREE_PROBE = every move of the last 40 decisions of our lost
# root games (probe_late.txt). Output: late/r0.txt, lines "probe".
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/late/probe_late.txt CLOS_FLOOR=26 FREE_ROUNDS=1 FREE_RMAX=100000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin 100000 2>&1 | grep -v "^  round" > /mnt/steamlibrary/g2048math/techA/cross/late/r0.txt
echo "late done" >> /mnt/steamlibrary/g2048math/techA/cross/late/r0.txt
