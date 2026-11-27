#!/bin/bash
# lccommon.sh (architecture agent, 2026-11-23, luck audit): a common luck column for the networks agent's gate files gb_f94, gb_w6, gb_t8w
# (1,000 games each from leaf_f94_16384, seed 41), computed after the games from their traces by luckcol with f94 in modes u2 and v1.
G=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; N=$G/speed/net
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for m in v1 u2; do for a in f94 w6 t8w; do
  /usr/bin/time -f "gb_$a $m: %e s wall" $N/luckcol_live $G/gb_$a.tr /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $m $N/lc/gb_$a.$m 2>&1 | grep -E "^luckcol|wall|panic|error" | cut -c1-200
done
for a in w6 t8w; do python3 runs/luckfit.py $N/lc/gb_f94.out --pair $N/lc/gb_$a.out --common .$m 2>&1; done; done
echo "lccommon done $(date +%H:%M)"
