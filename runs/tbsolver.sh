#!/bin/bash
# runs/tbsolver.sh WEIGHTS TAG W LOWT PROBEPOOL SPEC...: probability mode with ready patterns (spec lines "ready P
# CELL:EXP ..."): `tb solve --prob W --low LOWT TAG_<spec>.low --probe PROBEPOOL`. A ready board is worth 1, a move that
# makes a tile 2^G is worth W when the new tile touches its twin, any other exit 0. Policies TAG_<spec name>.pol.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
W=$1; TAG=$2; PW=$3; LT=$4; PP=$5; shift 5
for S in "$@"; do N=$(basename "$S" .txt); P=/mnt/steamlibrary/g2048math/tb/${TAG}_$N.pol
  [ -f "$P.done" ] && { echo "$N: already solved"; continue; }
  target/release/tb solve "$S" "$W" 8x6 "$P" --prob $PW --low $LT "${P%.pol}.low" --probe "$PP" | grep -v "half-sum [0-9]*[1-9] done" | tail -6
  [ "${PIPESTATUS[0]}" = 0 ] && touch "$P.done"
done
