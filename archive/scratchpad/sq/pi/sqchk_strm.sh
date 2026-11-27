#!/bin/bash
# sqchk_strm.sh (Lean 2026-11-27): the mapped --stream solve (blkud after the 10:36 change) against sq8y's files and against the
# in-memory solve. Top from 32836 (1.9e9 states), sq8y's settings; every layer file written compared with blk/sq8y's.
Q=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/sq8y
SD=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/strm_chk
O=$Q/chk_strm; rm -rf $O $SD
/usr/bin/time -f "%e s %M KB" $T/blkud 8 $B/arr.bin --arrin $B/arr.bin --smin 32836 --target 15 --scap 32848 --dup 10 --hcap 160 --u16 --outv 0 --eps 0.0002 --maskout $O --stream $SD 2>&1 | grep -E "mask table| s [0-9]+ KB|rror|panic"
n=0; e=0; for f in $(cd $O && find . -name "L*" -type f); do n=$((n+1)); cmp -s $O/$f $B/$f && e=$((e+1)); done; echo "stream u16: $e of $n layer files equal to sq8y's"; rm -rf $SD
