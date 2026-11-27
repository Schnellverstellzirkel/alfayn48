#!/bin/bash
# row frame against square frames, walls fixed, goal = a second 2^G next to the wall 2^G (cascade counted won), exact, from the empty region
B=/mnt/steamlibrary/g2048math/tgt_lean/release/mini
for G in $*; do a=$((G+3)); b=$((G+2)); c=$((G+1)); d=$G
  for W in 0 1; do
    echo "== G $G W $W row E D C B on the bottom edge"; $B 4 $G $W 12:$a,13:$b,14:$c,15:$d 2>&1 | grep -E "placement|states"
    echo "== G $G W $W square ED/CB"; $B 4 $G $W 0:$a,1:$b,4:$c,5:$d 2>&1 | grep -E "placement|states"
    echo "== G $G W $W square DE/CB"; $B 4 $G $W 0:$b,1:$a,4:$c,5:$d 2>&1 | grep -E "placement|states"
    echo "== G $G W $W square ED/BC"; $B 4 $G $W 0:$a,1:$b,4:$d,5:$c 2>&1 | grep -E "placement|states"
  done; done
