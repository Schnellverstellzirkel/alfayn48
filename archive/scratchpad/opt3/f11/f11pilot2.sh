#!/bin/bash
# data agent 2026-11-26 05:50: size of a late free11 window closure: roots = the first free11 board of tile sum 28672 + T (roots11_T.bin),
# the window ends at the 2048 (FREE_STOP12), f94 placeholder moves, deviations at 1/1024 (args: T N floors...). repr_freesolve12.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; T=$1; N=$2; shift 2
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for F in "$@"; do echo "=== T $T, floor 2^-$F, $N roots"
  FREE_STAGE11=1 FREE_STOP12=1 FREE_PI=1 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve12 $S/f11/roots11_$T.bin $N 2>&1 | grep -E "roots|layer (0|64|128|192|256|320) |lambda|KB|panicked|FREE_RMAX" | cut -c1-330
done
