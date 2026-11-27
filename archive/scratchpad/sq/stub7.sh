#!/bin/bash
# 1024 mobility in the scaled last squeeze: row 0 fixed (G+4..G+1 at cells 0..3), the stub 2^G allowed on a list of cells.
# The value is the best probability of making a second 2^G next to the stub, over policies that keep the row in place
# and the stub on a listed cell (any other move is an exit worth 0).
M=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail
fam(){ name=$1; G=$2; shift 2; P=""; for c in "$@"; do P="$P 0:$((G+4)),1:$((G+3)),2:$((G+2)),3:$((G+1)),$c:$G"; done
  o=$($M 4 $G 1 $P 2>&1); v=$(echo "$o" | grep -o "spawn: [0-9.]*" | cut -d' ' -f2 | head -1); n=$(echo "$o" | grep -o "spawn: [0-9.]*" | cut -d' ' -f2 | tr '\n' ' ')
  printf "%-26s G=%d  value at stub 7: %s   (per placement: %s)\n" "$name" $G "$v" "$n"; }
for G in 4 5; do for WF in 0 1; do export MINI_GOALCELL=7 MINI_WFAR=$WF; echo "goal cell 7, other pairs worth $WF";
fam "7 only"              $G 7
fam "7,6"                 $G 7 6
fam "7,6,5"               $G 7 6 5
fam "7,6,5,4 (row 1)"     $G 7 6 5 4
fam "7,11"                $G 7 11
fam "7,11,15 (column 3)"  $G 7 11 15
fam "7,6,11"              $G 7 6 11
fam "row 1 and column 3"  $G 7 6 5 4 11 15
done; done
