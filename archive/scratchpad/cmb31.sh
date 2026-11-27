#!/bin/bash
# cmb31.sh: the combination proposer on the network alone (no tables), from the arrival boards at 31744, three seeds, paired by seed.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for s in 3 4 5; do
  target/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 3686 $s 3 --pool /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/cmb31_A_$s.out 2>/dev/null | tail -1 | cut -c1-200
  target/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 3686 $s 3 --pool /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/cmb31_B_$s.out --combo 3 --cwhen 2 2>/dev/null | tail -2 | cut -c1-200
done
