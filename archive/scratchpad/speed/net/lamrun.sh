#!/bin/bash
# lamrun.sh (architecture agent, 2026-11-22): THEORY 9.64's tuning rule for G2048_MAXLAM on f94, no games. 3,000 boards (lam_boards.bin:
# 600 each of leaf_f94_16384, entry_24576, entry_28672, entry_30720, entry_31744), plain f94 search at cprob 0.05, values at 2 and 4
# plies, then 3 and 5, for L in 0 0.03 0.06 0.1 0.15. Resumable.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10   # f94 layout (player_live5.conf)
for p in "2 4" "3 5"; do set -- $p; for L in 0 0.03 0.06 0.1 0.15; do o=$N/lam_${1}${2}_$L.txt; [ -s $o ] && continue
  G2048_MAXLAM=$L $N/lamtune $NET $N/lam_boards.bin $1 $2 0.05 $o.part 2>&1 | sed "s/^/$1-$2 L=$L: /" && mv $o.part $o; echo "  at $(date +%H:%M)"; done; done
python3 -I $N/lamread.py
