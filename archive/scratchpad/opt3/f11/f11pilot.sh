#!/bin/bash
# data agent 2026-11-26 05:30: size of the free11 window policy closure (walls 16384 8192 4096 from the base games' first such board,
# through the 2048 to the 31744 stop), f94 placeholder moves, deviations at 1/1024, by floor (args: N roots, floors...). repr_freesolve12.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; N=$1; shift
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for F in "$@"; do echo "=== floor 2^-$F, $N roots"
  FREE_STAGE11=1 FREE_PI=1 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve12 $S/f11/roots11.bin $N 2>&1 | grep -E "roots|layer (0|1|3|7)?[0-9]?[0-9]{2}\b|lambda|KB|panicked|FREE_RMAX|under the floor" | awk 'NR%1==0' | cut -c1-330
done
