#!/bin/bash
# G=5 2-ply play: chained gap shift (G=3 full, G=4 and G=5 no-gap stored), then reach-pruned no-gap storage with the bag below the cut
P3=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3c.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
echo "== chain, exact on no-gap"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3c.bin MINI_PLAY=0 MINI_PLY=2 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^play\|^store"
for f in 0.99 0.999 0.9999; do echo "== prune $f, bag below"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=$f /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 2>&1 | grep "^play\|^store\|^prune\|Maximum resident"; done
echo "== chain + prune 0.999"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3c.bin MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.999 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^play\|^store\|^prune"
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3c.bin
