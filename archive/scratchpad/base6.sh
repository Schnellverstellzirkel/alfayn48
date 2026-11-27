#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 3 9 --membound --shared f94:6 -- bash $S/tcpu.sh base 6 1000 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin > $S/tfl_base_6.log 2>&1
for f in a.out b.out a.log b.log; do ln -sf $S/tfl_base_6_$f $S/tf_base_6_$f; done
bash $S/chainRs.sh d20_s8.bin 6
