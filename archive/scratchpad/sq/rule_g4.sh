#!/bin/bash
# rule plus exceptions on the solved row-1 stage at G=4, rules 0 1 2
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for k in 0 1 2; do RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep rule; done
