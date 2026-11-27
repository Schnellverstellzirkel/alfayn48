#!/bin/bash
# search-drop filter on the G=5 99.99% cut (G=4 cut at 99.99% too, W there; G=3 full): kept states a 1-ply search reproduces within t are dropped
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3d.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_PLAY=0 MINI_SELF=1 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3d.bin MINI_SELFDUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g4d.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^self"
for t in 1e-4 1e-3; do echo "== drop t $t"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.9999 MINI_MASS4=0.9999 MINI_DROP=$t MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4d.bin MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3d.bin /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 2>&1 | grep "^play\|^prune\|^drop\|Maximum resident"; done
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3d.bin /mnt/steamlibrary/g2048math/lab_dump/row1_g4d.bin
