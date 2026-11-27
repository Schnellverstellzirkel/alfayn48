#!/bin/bash
# gap shift: per board the lowest absent free level j; tiles above j one exponent lower. Stats, then play with gap leaves (fallback exact or bag)
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3g.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
echo "== G=4 from G=3 stats"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3g.bin MINI_PLAY=0 MINI_GAPSTAT=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^gap"
echo "== G=5 from G=4 stats"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=0 MINI_GAPSTAT=1 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^gap"
for fb in exact bag; do for y in 1 2; do echo "G=4 from G=3, fallback $fb"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3g.bin MINI_PLAY=0 MINI_PLY=$y MINI_GAPFB=$fb /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^play"; done; done
for fb in exact bag; do for y in 1 2; do echo "G=5 from G=4, fallback $fb"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=0 MINI_PLY=$y MINI_GAPFB=$fb /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^play"; done; done
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3g.bin
