#!/bin/bash
# squeeze/run1.sh: build endsolve, then lower and upper bounds (SMAX 32816) of the last boards of base game 8, all moves (ND 4)
# and without the move away from the heaviest edge (ND 3).
T=/mnt/steamlibrary/g2048math/techA; cd $T/src_t3 && CARGO_TARGET_DIR=$T/target cargo build --release --offline --bin endsolve 2>&1 | tail -2
cd $T/loss/squeeze
while read dl b; do for nd in 4 3; do for be in 0 1; do echo "dl $dl board $b nd $nd beyond $be"; timeout 1200 $T/target/release/endsolve board $b 300000000 $nd 32816 $be 2>&1 | tail -4; done; done; done < g8.txt > run1.out 2>&1
echo "run1 done" >> run1.out
