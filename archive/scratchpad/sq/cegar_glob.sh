#!/bin/bash
# CEGAR step 1 on the G=4 4-row stage, key 2 plus one relation everywhere: bits 1 pairs in rows 2-3, 2 cell of the largest lower tile,
# 4 merge-up mask into row 1, 8 empty mask of row 2, 16 tile under the stub, 32 vertical pairs rows 2-3, 64 column of the largest row-2 tile, 128 empty mask of row 3
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for b in 1 2 4 8 16 32 64 128; do echo "bits $b everywhere"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=11 MINI_BITS=$b /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep "looks up\|alone"; done
