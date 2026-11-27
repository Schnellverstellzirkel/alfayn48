#!/bin/bash
# one-ply play on a compact value (class means of the exact value), G=4 row-1 stage, exact exceptions
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for k in 10 11 12; do RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep rule | grep -v "by layer"; done
