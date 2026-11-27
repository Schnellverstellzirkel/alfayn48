#!/bin/bash
# bits: quantized class values; exceptions of exceptions (second class rule only where the first misses)
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for qb in 4 6 8 12 16; do echo "quant $qb"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=11 MINI_QUANT=$qb /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep "looks up\|alone"; done
for r2 in "12 0" "8 2" "8 66" "12 2"; do set -- $r2; echo "rule2 $1 bits $2"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=11 MINI_RULE2=$1 MINI_BITS2=$2 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep "rule2\|then\|alone"; done
