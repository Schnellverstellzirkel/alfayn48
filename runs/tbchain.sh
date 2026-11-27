#!/bin/bash
# runs/tbchain.sh WEIGHTS TAG SPEC[:novalues]...: solve frames in the order given (later in the game first), each one
# chained into all the frames solved before it: an exit afterstate that lies in one of them takes its exact value in
# place of the network's (tb solve --next). Every exit is valued (--eager). Policies TAG_<spec>.pol and values
# TAG_<spec>.val in /mnt/steamlibrary/g2048math/tb. A spec marked :novalues is the target of no later frame.
# VMAX=H in the environment keeps only the layers up to half-sum H in the value files (tb solve --vmax).
# Table rule and G2048_LOADFROM from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math/tb; W=$1; TAG=$2; shift 2; NEXT=""
for X in "$@"; do S=${X%:novalues}; N=$(basename "$S" .txt); P=$M/${TAG}_$N.pol; V=$M/${TAG}_$N.val
  if [ ! -f "$P.done" ]; then
    if [ "$X" = "$S" ]; then VO="--values $V ${VMAX:+--vmax $VMAX}"; else VO=""; fi
    target/release/tb solve "$S" "$W" 8x6 "$P" --eager $VO $NEXT | grep -E "^G =|^solved" | cut -c1-150
    [ "${PIPESTATUS[0]}" = 0 ] && touch "$P.done" || exit 1
  else echo "$N: already solved"; fi
  [ "$X" = "$S" ] && NEXT="$NEXT --next $S:$V"
done
exit 0
