#!/bin/bash
# livechk.sh (Lean 2026-11-27): do live st11k's settings reproduce its mask? Top solve from 30784 with --away 0.5 and a flat --outv 0
# (no --exitval), with and without --u16, and every layer file written compared with blk/st11k's file of the same name.
PI=/mnt/steamlibrary/g2048math/lean_pi; T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/st11k
for v in u16 f32; do O=$PI/chk_$v; rm -rf $O; X=""; [ $v = u16 ] && X="--u16"
  $T/blkud 6 $B/arr.bin --arrin $B/arr.bin --smin 30784 --target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.5 $X --outv 0 --eps 0.0002 --maskout $O 2>&1 | grep -E "mask table|rror|panic"
  n=0; e=0; for f in $(cd $O && find . -name "L*" -type f); do n=$((n+1)); cmp -s $O/$f $B/$f && e=$((e+1)); done; echo "$v: $e of $n layer files equal to live st11k's"; done
