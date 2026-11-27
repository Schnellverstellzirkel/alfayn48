#!/bin/bash
# runs/tbsolve.sh WEIGHTS TAG SPEC...: solve the frames (src/bin/tb.rs) and write their policies to
# /mnt/steamlibrary/g2048math/tb/TAG_<spec name>.pol. Table rule and G2048_LOADFROM from the environment.
# TBMODE=--eager values every move that leaves a frame with the network; the default values such a move only when it
# makes a tile 2^G or when no other move exists.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
W=$1; TAG=$2; shift 2
for S in "$@"; do N=$(basename "$S" .txt); P=/mnt/steamlibrary/g2048math/tb/${TAG}_$N.pol
  [ -f "$P.done" ] && { echo "$N: already solved"; continue; }
  target/release/tb solve "$S" "$W" 8x6 "$P" $TBMODE | grep -v "half-sum [0-9]*[1-9] done" | tail -3
  [ "${PIPESTATUS[0]}" = 0 ] && touch "$P.done"
done
