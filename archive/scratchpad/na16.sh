#!/bin/bash
# na16.sh TAG SEEDS GAMES -- extra flags: the network alone (no table, no frame) from the 16384 arrival boards, on the GPU
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
TAG=$1; SEEDS=$2; GAMES=$3; shift 3
for s in $SEEDS; do t0=$(date +%s)
  $S/luck_g2 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $GAMES $s 3 --pool /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --out $S/na16_${TAG}_$s.out --gpuflight 256 "$@" 2>/dev/null | grep "^luck" | tail -3 | cut -c1-200
  echo "$TAG seed $s: $(( $(date +%s) - t0 )) s"
done
