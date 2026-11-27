#!/bin/bash
# lab33f_all.sh (Lean 2026-11-27, coordinator 14:22): the 3x3 frame lab at targets 256 and 512, P4 0.1 and 0.2, G 4 to 6.
L=/mnt/steamlibrary/g2048math/lean_sq
for T in 8 9; do for Q in 0.1 0.2; do G2048_P4=$Q /mnt/steamlibrary/g2048math/tgt_lean/release/lab33f $T 4,5,6 > $L/lab33f_${T}_p$Q.txt 2>&1; done; done
