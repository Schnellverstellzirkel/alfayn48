#!/bin/bash
B=/mnt/steamlibrary/g2048math/solver/target/release/depth
for lm in "0 1" "0 4" "2 1" "2 4" "0 16"; do set -- $lm; echo "lambda $1 mu $2"; $B 3 3 9 $1 1,2,3 $2 2>/dev/null | grep "^depth" | cut -c1-40; done
