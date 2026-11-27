#!/bin/bash
# Build the given Lean modules of g2048math with Lean 4.35, in order, and print status and time for each.
L=/mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean
cd /mnt/steamlibrary/g2048math
OUT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/build
mkdir -p $OUT
for m in "$@"; do
  s=$(date +%s.%N)
  LEAN_PATH=. $L -o $m.olean $m.lean > $OUT/$m.log 2>&1
  rc=$?
  e=$(date +%s.%N)
  printf "%s rc=%d t=%.1f err=%d sorry=%d axioms:%s\n" $m $rc $(echo "$e - $s" | bc) $(grep -c 'error' $OUT/$m.log) $(grep -c 'sorry' $OUT/$m.log) "$(grep -o 'depends on axioms: \[[^]]*\]' $OUT/$m.log | sort -u | tr '\n' ';')"
done
