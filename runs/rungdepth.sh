#!/bin/bash
# runs/rungdepth.sh WEIGHTS POOL TAG PLYSPEC GAMES [extra luck args]: luck-adjusted 32768 rate from a pool of arrival
# boards (made by `luck --dump`), with at most GAMES games (the pool can be smaller). One line per run in eval/rung.txt,
# and the rate of each rung in eval/rung_detail.txt (runs/rungs.py). Only the tables these boards can read are loaded.
# The table rule of the network comes from the environment, as for luck.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
ulimit -n 65536 2>/dev/null   # labelled tables keep three files per layer open
W=$1; POOL=$2; TAG=$3; SPEC=$4; G=$5; shift 5
[ -f "$POOL" ] || { echo "no pool $POOL"; exit 1; }
N=$(( $(stat -c %s "$POOL") / 8 )); [ "$G" -gt "$N" ] && G=$N
T0=$(date +%s)
target/release/luck "$W" 8x6 "$G" 7 "$SPEC" --pool "$POOL" --lazy --out "eval/luck_$TAG.txt" "$@" || exit 1
python3 runs/rungs.py "eval/luck_$TAG.txt" >> eval/rung_detail.txt
L=$(python3 runs/luckfit.py "eval/luck_$TAG.txt" --line)
echo "$TAG | $(basename "$POOL") | ply $SPEC $* | $L | $(( $(date +%s) - T0 )) s wall" >> eval/rung.txt
tail -1 eval/rung.txt
