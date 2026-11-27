#!/bin/bash
# exact last squeeze scaled down: fixed cells listed in decreasing order, smallest (2^G) last; free = the other cells
M=/mnt/steamlibrary/g2048math/tgt_lean/release/mini
run(){ name=$1; G=$2; cells=$3; set -- $cells; F=$#; p=""; i=0; for c in $cells; do p="$p${p:+,}$c:$((G+F-1-i))"; i=$((i+1)); done
  for W in 0 1; do v=$($M 4 $G $W $p 2>&1 | grep -o "spawn: [0-9.]*" | cut -d' ' -f2); printf "%-14s G=%d free=%2d W=%d value %s\n" $name $G $((16-F)) $W $v; done; }
# free 7 (9 fixed)
for G in 6 5 7; do
run 4410_L      $G "0 1 2 3 7 6 5 4 8"
run 4320        $G "0 1 2 3 6 5 4 8 9"
run 3330_hook   $G "0 1 2 6 5 4 8 9 10"
run 4221        $G "0 1 2 3 5 4 8 9 12"
done
# free 8 (8 fixed)
for G in 7 6; do
run 4400_rows   $G "0 1 2 3 7 6 5 4"
run 4310        $G "0 1 2 3 6 5 4 8"
run 4220        $G "0 1 2 3 5 4 8 9"
run 3320        $G "0 1 2 6 5 4 8 9"
run 3311        $G "0 1 2 6 5 4 8 12"
done
