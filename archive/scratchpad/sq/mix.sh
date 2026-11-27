#!/bin/bash
# where the shifted player's loss sits (MINI_MIXSTAT): G=5 over exact G=4, single shift, 2-ply, k = 4 and k = 3
D=/mnt/steamlibrary/g2048math/lab_dump; M=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail
P4=""; P5=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
export RAYON_NUM_THREADS=2 MINI_GOALCELL=7
MINI_DUMP=$D/row1_g4m.bin $M 4 4 1 $P4 > /dev/null
for k in 4 3; do echo "== k $k, single shift"; MINI_GAPK=$k MINI_MIXSTAT=1 MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$D/row1_g4m.bin $M 4 5 1 $P5 2>&1 | grep "^play\|^mixstat"; done
rm -f $D/row1_g4m.bin
