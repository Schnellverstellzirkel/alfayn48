#!/bin/bash
# networks agent 2026-11-25 13:30: which part scrambles the move order? absolute anchored backup (TDEXP=2), 3 passes, no file
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDWINAFF=1 G2048_TDEXP=2 G2048_TDCOW=1 RAYON_NUM_THREADS=4
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for arm in "0.01 0" "0.001 0" "0.001 0.001"; do set -- $arm
  echo "=== arm eta $1 mceta $2"
  G2048_TDMCETA=$2 $S/pd/tdtrace_exp4 $M/nets/j11_ema_f94.bin 8x6 /dev/null --tables 6,7,8,9,10 --lo 30720 --hi 65536 --eta $1 --epochs 3 --hold 20 $M/traces/base/c_a81d905e0877_empty_4000_1.tr
done
