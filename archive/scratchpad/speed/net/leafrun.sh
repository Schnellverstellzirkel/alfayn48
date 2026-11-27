#!/bin/bash
# leafrun.sh (architecture agent, 2026-11-23): THEORY 9.72's data rule for the leaf curvature a, no games. Roots of the 32512 band in the
# arrival study's base traces (ar_base_31001/31002.tr, frozen conf, from empty), f94 search at 4 plies, cprob 0.05, leaf map at C = 239116
# from 32512, a in 0 -1 -2 -4 -6 -8; then leafread.py.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for A in 0 -1 -2 -4 -6 -8; do o=$N/lt_$A.txt; [ -s $o ] && continue
  if [ $A = 0 ]; then $N/leaftune $NET $o.part 4 0.05 32512 $N/ar_base_31001.tr $N/ar_base_31002.tr; else G2048_LEAFA=$A G2048_LEAFC=239116 G2048_LEAFLO=32512 $N/leaftune $NET $o.part 4 0.05 32512 $N/ar_base_31001.tr $N/ar_base_31002.tr; fi
  [ -s $o.part ] && mv $o.part $o; echo "a=$A at $(date +%H:%M)"; done
python3 $N/leafread.py   # not -I: numpy is in the user site
