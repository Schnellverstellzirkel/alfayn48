#!/bin/bash
B=/mnt/steamlibrary/g2048math/solver/target/release/depth
for l in 0 1 2 4; do $B 3 3 9 $l 1,2,3 2>/dev/null | grep "^depth"; done
