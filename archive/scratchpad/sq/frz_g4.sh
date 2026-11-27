#!/bin/bash
# rule plus exceptions on the frozen-stub stage (stub fixed on cell 7, value 0.59), G=4
for k in 0 1 2; do for t in 1e-6 1e-3 1e-2; do RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=$k MINI_TOL=$t /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 0:8,1:7,2:6,3:5,7:4 | grep rule | grep -v "by layer"; done; done
