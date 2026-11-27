#!/bin/bash
# runs/player.sh GAMES SEED OUT [POOL] [extra luck arguments]: play with THE player of runs/player.conf.
# Environment: PLAYER_CONF (another configuration file), PLAYER_PLY (overrides the depth), PLAYER_DROP="name ..." (leave
# out layers for an ablation: tbx, env, frames, the base name of a table such as st13c, or rel_NAME for a relabelled table), PLAYER_NET (another network file), PLAYER_BIN (another build of luck, so that a paired test keeps one binary while the source changes).
# Prints the layers, fails if a file is missing, keeps the full log next to OUT, prints who decided the moves.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
. "${PLAYER_CONF:-runs/player.conf}"
GAMES=$1; SEED=$2; OUT=$3; POOL=$4; shift 4 2>/dev/null
drop() { case " $PLAYER_DROP " in *" $1 "*) return 0;; esac; return 1; }
NET=${PLAYER_NET:-$NET}
# the depth rule of player.conf (2b) and where its search runs: the GPU flight, or the CPU with the same bytes
RARGS=""
if [ -n "$RULE" ] && ! drop rule; then PLY=${RULEPLY:-$PLY}; RARGS="$RULE"
  if [ -n "$FLIGHT" ] && [ "${PLAYER_FLIGHT:-1}" != 0 ]; then RARGS="$RARGS --gpuflight $FLIGHT"
  else export G2048_TTBITS=14 G2048_LCBITS=16; RARGS="$RARGS --fold"; fi
fi
PLY=${PLAYER_PLY:-$PLY}
ulimit -n 262144 2>/dev/null || ulimit -n 65536 2>/dev/null
[ -f "$NET" ] || { echo "player: network $NET is missing"; exit 2; }
ARGS=""; echo "player: network $(basename $NET), ${PLY}-ply"; [ -n "$RARGS" ] && echo "player: depth rule $RARGS"
for d in "${UMASK[@]}"; do n=$(basename $d); drop $n && { echo "player: table $n LEFT OUT"; continue; }
  [ -f "$d/meta.txt" ] || { echo "player: table $d is missing"; exit 2; }; ARGS="$ARGS --umask $d"; echo "player: table $n"; done
for d in "${UMASKREL[@]}"; do n=$(basename $d); drop rel_$n && { echo "player: relabelled table $n LEFT OUT"; continue; }
  [ -f "$d/meta.txt" ] || { echo "player: table $d is missing"; exit 2; }; ARGS="$ARGS --umaskrel $d"; echo "player: table $n read through the relabelling of three parked tiles (from tile sum ${UMASKRELMIN:-0})"; done
for d in "${UMASKREL2[@]}"; do n=$(basename $d); drop rel2_$n && { echo "player: relabelled table $n LEFT OUT"; continue; }
  [ -f "$d/meta.txt" ] || { echo "player: table $d is missing"; exit 2; }; ARGS="$ARGS --umaskrel2 $d"; echo "player: table $n read through the relabelling of two parked tiles"; done
[ $(( ${#UMASKREL[@]} + ${#UMASKREL2[@]} )) -gt 0 ] && [ -n "$UMASKRELMIN" ] && ARGS="$ARGS --umaskrelmin $UMASKRELMIN"
[ $(( ${#UMASKREL[@]} + ${#UMASKREL2[@]} )) -gt 0 ] && [ -n "$UMASKRELTOP" ] && { ARGS="$ARGS --umaskreltop $UMASKRELTOP"; echo "player: relabelled tables only with a tile of 2^$UMASKRELTOP on the board"; }
if [ "$FRAMES" = 1 ] && ! drop frames; then TB="$PLAYER_TBFIRST"
  for d in $M/tb/f94_*_g9_*.pol.done $M/tb/f94ch_*.pol.done $M/tb/f94_*_g8_*.pol.done $M/tb/f94_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); n=${n#f94ch_}; s=runs/tbspec/${n#f94_}.txt; [ -f "$s" ] || s=runs/tbspec/$n.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done
  nf=$(echo $TB | tr ' ' '\n' | grep -c pol); echo "player: $nf frames"; [ "$nf" -ge 50 ] || { echo "player: frames are missing"; exit 2; }; ARGS="$ARGS $TB"
  [ "$TBX" = 1 ] && ! drop tbx && { ARGS="$ARGS --tbx"; echo "player: frame moves that leave every frame go to the search"; }
fi
if [ -n "$ENVPOL" ] && ! drop env; then [ -f "$ENVPOL" ] || { echo "player: $ENVPOL is missing"; exit 2; }; ARGS="$ARGS --envpol $ENVPOL --envlast"; echo "player: envelope table after the frames"; fi
LOG=${OUT%.*}.log
${PLAYER_BIN:-${BIN:-target/release/luck}} "$NET" $ARCH $GAMES $SEED $PLY ${POOL:+--pool $POOL} --out "$OUT" $ARGS $RARGS "$@" > "$LOG" 2>&1 || { echo "player: luck failed"; tail -3 "$LOG"; exit 3; }
grep -E "umask|frame|envelope|table" "$LOG" | grep -v "^luck | /" | cut -c1-200
tail -1 "$LOG" | cut -c1-300
python3 runs/luckfit.py "$OUT" --line
