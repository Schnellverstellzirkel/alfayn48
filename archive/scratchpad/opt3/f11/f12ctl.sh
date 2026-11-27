#!/bin/bash
# data agent 2026-11-26 05:40: control for f11pilot.sh: the free12 roots (roots562.bin) under the same settings (f94 moves, 1/1024
# deviations) at the given floors, to compare how fast mass falls under the floor.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for F in "$@"; do echo "=== free12 control, floor 2^-$F"
  FREE_PI=1 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve12 $S/f12pol/roots562.bin 562 2>&1 | grep -E "roots|layer (0|64|128|192|256|320|384|448) |lambda|KB|panicked|FREE_RMAX" | cut -c1-330
done
