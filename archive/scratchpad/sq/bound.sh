#!/bin/bash
# certified residual bound on the shifted table, then search with dead leaves set to 0
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
for k in 1 2; do echo "G=4 from G=3"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3.bin MINI_PLAY=$k MINI_BOUND=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^bound"; done
for k in 2 3; do echo "G=5 from G=4"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=$k MINI_BOUND=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^bound"; done
for k in 2; do for y in 1 2; do echo "G=4 from G=3, dead leaves 0"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3.bin MINI_PLAY=$k MINI_PLY=$y MINI_DEADZERO=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^play"; done; done
for k in 2 3; do for y in 1 2; do echo "G=5 from G=4, dead leaves 0"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=$k MINI_PLY=$y MINI_DEADZERO=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^play"; done; done
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3.bin
