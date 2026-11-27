#!/bin/bash
# the multi-scale solve on the lab ladder: no-gap values solved backward with gap children read one stage lower (W), then 2-ply play over W
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
E="RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_SELF=1"
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3s.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
echo "== G=4 W over exact G=3"; env $E MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3s.bin MINI_SELFDUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g4w.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^self\|^play"
echo "== G=5 W over exact G=4"; env $E MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 2>&1 | grep "^self\|^play\|Maximum resident"
echo "== G=5 W over G=4 W over exact G=3 (the full chain)"; env $E MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4w.bin MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3s.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 | grep "^self\|^play"
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3s.bin /mnt/steamlibrary/g2048math/lab_dump/row1_g4w.bin
