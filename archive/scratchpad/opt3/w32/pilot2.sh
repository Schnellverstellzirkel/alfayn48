#!/bin/bash
# data agent 2026-11-26 21:00: pilot.sh with a roots file as the first argument; sizing pilot of the free model after 31744 (coordinator: BLIST live PI on 31744 to the 32768, rooted at
# the 5,567 rung-4 arrivals). repr_freesolve13, free12 keys (walls masked), no stop: the closure runs to the second 2048 (won, real
# 0.9997 in the base games), f94 greedy as the placeholder policy, round 0 only. A 1/K sample of the roots at floor 2^-(F - log2 K)
# stands for the full run at 2^-F (same floor relative to a root). Args: pairs K:F.
W=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32
ROOTS=$1; NR=$(( $(stat -c %s $ROOTS) / 8 )); shift
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
for kf in "$@"; do K=${kf%%:*}; F=${kf##*:}; FL=$(python3 -c "import math; print($F - math.log2($K))"); N=$(( (NR + K - 1) / K ))
  echo "=== sample 1/$K ($N roots), floor 2^-$FL (full-run equivalent 2^-$F)"
  CLOS_SAMPLE=$K CLOS_FLOOR=$FL FREE_ROUNDS=1 FREE_RMAX=30000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve13 $ROOTS $N 2>&1 | grep -E "roots with|layer (0|128|256|384|512) |lambda|KB|FREE_RMAX|panicked" | cut -c1-330
done
