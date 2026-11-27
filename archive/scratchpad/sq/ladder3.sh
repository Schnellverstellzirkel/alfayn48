#!/bin/bash
# 3-row ladder of the row-1 stage: row G+4..G+1 fixed, stub G on row 1, row 2 free; G = 4 to 9; rules 1, 11, 21, 31
for G in 4 5 6 7 8 9; do P=""; for c in 7 6 5 4; do P="$P 0:$((G+4)),1:$((G+3)),2:$((G+2)),3:$((G+1)),$c:$G"; done
  for k in 1 10 11 21 31; do for dl in 0 1e-3; do [ $k -lt 20 ] && [ $dl != 0 ] && continue
    echo "G $G rule $k delta $dl"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k MINI_DELTA=$dl /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 3 $G 1 $P | grep "rule\|states" | grep -v "by layer"; done; done; done
