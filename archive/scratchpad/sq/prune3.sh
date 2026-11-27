#!/bin/bash
# G=5 2-ply with both stages pruned by reach: G=5 no-gap states kept for f of their exact-play mass (exact values), G=4 no-gap images kept for f
# of the mass G=5 exact play sends into G=4 (self-solved W over exact G=3), bags below both cuts, G=3 full
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3r.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_PLAY=0 MINI_SELF=1 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3r.bin MINI_SELFDUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g4r.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^self"
for f in 0.99 0.999 0.9999; do echo "== cut $f at all three stages"; RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=$f MINI_MASS4=$f MINI_MASS3=$f MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4r.bin MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3r.bin /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 2>&1 | grep "^play\|^prune\|^bags\|Maximum resident"; done
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3r.bin /mnt/steamlibrary/g2048math/lab_dump/row1_g4r.bin
