#!/bin/bash
# Build every Lean file of g2048math with Lean 4.35, dependencies first, and record status and time.
L=/mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean
cd /mnt/steamlibrary/g2048math
OUT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/build
mkdir -p $OUT
first="Popcount Cert Envelope"
rest=$(ls *.lean | sed 's/\.lean$//' | grep -vxE 'Popcount|Cert|Envelope')
for m in $first $rest; do
  s=$(date +%s.%N)
  LEAN_PATH=. $L -o $m.olean $m.lean > $OUT/$m.log 2>&1
  rc=$?
  e=$(date +%s.%N)
  printf "%s rc=%d t=%.1f warn=%d err=%d\n" $m $rc $(echo "$e - $s" | bc) $(grep -c warning $OUT/$m.log) $(grep -c error $OUT/$m.log)
done
