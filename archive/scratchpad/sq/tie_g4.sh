#!/bin/bash
# G=4 4-row stage: class rules with looked-up class counts, and in-class tiebreaks (21 most empties, 31 order) at several deltas
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for kd in 10:0 11:0 12:0 21:1e-4 21:1e-3 21:1e-2 31:1e-3 22:1e-3; do k=${kd%:*}; dl=${kd#*:}; echo "rule $k delta $dl"
  RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k MINI_DELTA=$dl /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep rule | grep -v "by layer"; done
