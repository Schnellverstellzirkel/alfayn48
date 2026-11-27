#!/bin/bash
# tolerance sweep: the rule's move is kept when it loses at most tol; G=4 row-1 stage
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
for k in 0 1; do for t in 1e-4 1e-3 1e-2 3e-2; do RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k MINI_TOL=$t /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep rule | grep -v "by layer"; done; done
