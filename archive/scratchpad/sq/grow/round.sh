#!/bin/bash
# one round of list growth: re-solve levels L2..L5 on the lists in R (arr_union_L{L}.bin), then re-measure the chained store on real roots
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; R=$1; B=/mnt/steamlibrary/g2048math/tgt_lean/release/blkud
ROOTS=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/roots32512_plain9999.bin
for L in 5 4 3 2; do echo "== scale $L"; /usr/bin/time -v $B $((8-L)) $R/arr_union_L$L.bin --arrin $R/arr_union_L$L.bin --smin $((32512>>L)) --scap $(((32848>>L)+64)) --target $((15-L)) --dup $((10-L)) --u16 --keepout $S/keep9999_L$L.bin $R/keep9999v_L$L.bin --bagout $R/bag_L$L.bin 2>&1 | grep -E "^--arrin|^G = |^keep|^bag|solved in|Elapsed|Maximum resident|rror|panic"; done
echo "== exit census"; /mnt/steamlibrary/g2048math/tgt_lean/release/exitarr "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" $R $ROOTS $R/exit 0.9 2>&1 | grep -v "^   [0-9a-f]\{16\}"
echo "== data's 2-ply read, real roots, base"; S2P_ROOTS=$ROOTS /usr/bin/time -f '%e s %M KB' /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_store2ply "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" 2>&1
echo "== data's 2-ply read, real roots, diagnostics"; S2P_ROOTS=$ROOTS S2P_DIAG=1 S2P_DIAGONLY=1 /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_store2ply "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" 2>&1
