#!/bin/bash
B=/mnt/steamlibrary/g2048math/solver/target/release/count
for a in "3 3 8" "4 2 7" "4 3 6" "4 3 7" "4 3 8" "4 3 9" "5 2 6" "5 2 7" "5 2 8" "5 2 9" "6 2 7" "6 2 8" "6 2 9"; do timeout 600 $B $a 30000000; done
