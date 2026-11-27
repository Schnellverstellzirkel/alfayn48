#!/bin/bash
P3=""; P4=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3t.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
for y in 1 2; do echo "== G=4 W over exact G=3, ply $y"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=$y MINI_SELF=1 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3t.bin /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 2>&1 | grep "^self\|^play\|Maximum resident"; done
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3t.bin
