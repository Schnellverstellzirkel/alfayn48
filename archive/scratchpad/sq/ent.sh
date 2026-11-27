#!/bin/bash
P4=""; P5=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
echo "G=4"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_ENTROPY=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep entropy
echo "G=5"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_ENTROPY=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep entropy
