#!/bin/bash
# data agent 2026-11-25 23:25: does a heavier deviation weight raise the certified count? repr_freesolve8 FREE_PI with the layout stop
# fit, f94 placeholder moves, deviations at 1/32 (f12pi_t0 used 1/1024 and freesolve7 with the tile-sum stop). Gain dump deleted after.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for O in 0.0009765625 0.03125; do echo "=== open0 $O"
FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=$D/gaint1.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve8 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | grep -E "PI, [0-9]+ states with policy weight, move from f94|deviation|lambda|KB|FREE_RMAX" | cut -c1-420
rm -f $D/gaint1.bin; done
