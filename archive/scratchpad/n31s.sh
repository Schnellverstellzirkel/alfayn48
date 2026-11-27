#!/bin/bash
# n31.sh TAG SEEDS -- extra luck flags: network alone from the 31744 arrival boards, 3,686 games per seed
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
TAG=$1; SEEDS=$2; shift 2
for s in $SEEDS; do
  t0=$(date +%s)
  /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/luck_s2 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 3686 $s 3 --pool /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --fold --out $S/n31_${TAG}_$s.out "${@//SEED/$s}" 2>/dev/null | grep "^luck" | tail -3 | cut -c1-220
  echo "$TAG seed $s: $(( $(date +%s) - t0 )) s"
done
