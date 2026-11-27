#!/bin/bash
# u8chk.sh (Lean 2026-11-27): do my blkud and uni8q's flags reproduce blk/uni8q's files? Top from 32832 (4.2e8 states), u16 and f32 with
# exits at outv 0, and u16 with --exitval lin of zeros (the coordinator's zero-value check for the exit-value re-solve).
Q=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/uni8q
for v in u16 f32 lin0; do O=$Q/u8chk_$v; rm -rf $O; X=""; [ $v != f32 ] && X="--u16"; [ $v = lin0 ] && X="--u16 --exitval lin:$Q/lin_zero.txt"
  $T/blkud 8 $B/arr.bin --arrin $B/arr.bin --smin 32832 --target 15 --scap 32848 --dup 10 --hcap 160 $X --outv 0 --eps 0.0002 --maskout $O 2>&1 | grep -E "mask table|rror|panic"
  n=0; e=0; for f in $(cd $O && find . -name "L*" -type f); do n=$((n+1)); cmp -s $O/$f $B/$f && e=$((e+1)); done; echo "$v: $e of $n layer files equal to uni8q's"; rm -rf $O; done
