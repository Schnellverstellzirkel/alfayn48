#!/bin/bash
# sqchk.sh (Lean 2026-11-27): do my solver and sq8y's settings reproduce its files with exits worth 0? Top from 32836 (1.9e9 states):
# blkud 8 with --target 15 --scap 32848 --dup 10 (two 1024s win) --hcap 160 --outv 0 --eps 0.0002, with --u16 and with f32, and every
# layer file written compared with blk/sq8y's file of the same name.
Q=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/sq8y
for v in u16 f32; do O=$Q/chk_$v; rm -rf $O; X=""; [ $v = u16 ] && X="--u16"
  $T/blkud 8 $B/arr.bin --arrin $B/arr.bin --smin 32836 --target 15 --scap 32848 --dup 10 --hcap 160 $X --outv 0 --eps 0.0002 --maskout $O 2>&1 | grep -E "mask table|rror|panic"
  n=0; e=0; for f in $(cd $O && find . -name "L*" -type f); do n=$((n+1)); cmp -s $O/$f $B/$f && e=$((e+1)); done; echo "$v: $e of $n layer files equal to sq8y's"; done
