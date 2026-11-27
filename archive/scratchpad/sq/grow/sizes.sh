#!/bin/bash
# sizes.sh R: peak estimate of each level on the lists in R; L1 at three content caps
R=$1; B=/mnt/steamlibrary/g2048math/tgt_lean/release/blkud
one() { L=$1; shift; echo "== scale $L $*"; /usr/bin/time -f '%e s %M KB' $B $((8-L)) $R/arr_union_L$L.bin --arrin $R/arr_union_L$L.bin --smin $((32512>>L)) --scap $(((32848>>L)+64)) --target $((15-L)) --dup $((10-L)) --u16 --size2 --profile "$@" 2>&1 | grep -E "^G = |live layers|peak|rror|panic| s [0-9]+ KB"; }
one 1; one 1 --hcap 100; one 1 --hcap 104; one 1 --hcap 116
for L in 2 3 4 5; do one $L; done
echo done > $R/sizes.done
