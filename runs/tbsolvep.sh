#!/bin/bash
# runs/tbsolvep.sh WEIGHTS TAG W SPEC...: as runs/tbsolve.sh in probability mode (tb solve --prob W): no reward and no
# network, a goal merge is worth 1 when the new tile touches its twin or the smallest chain tile and W otherwise,
# every other exit 0. Policies TAG_<spec name>.pol.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
W=$1; TAG=$2; PW=$3; shift 3
for S in "$@"; do N=$(basename "$S" .txt); P=/mnt/steamlibrary/g2048math/tb/${TAG}_$N.pol
  [ -f "$P.done" ] && { echo "$N: already solved"; continue; }
  target/release/tb solve "$S" "$W" 8x6 "$P" --prob $PW | grep -v "half-sum [0-9]*[1-9] done" | tail -3
  [ "${PIPESTATUS[0]}" = 0 ] && touch "$P.done"
done
