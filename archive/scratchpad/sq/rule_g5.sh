#!/bin/bash
# rule plus exceptions on the row-1 stage at G=5 (row 512 256 128 64, stub 32 on row 1), rules 1, 11, 21 (memory about 4.4 GB: val, vr, vs, reach, vh at 195M f32 each)
P=""; for c in 7 6 5 4; do P="$P 0:9,1:8,2:7,3:6,$c:5"; done
for k in 1 11 21; do RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_RULE=$k MINI_DELTA=1e-3 /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P 2>&1 | grep "rule\|placement\|Maximum resident\|states" | grep -v "by layer"; done
