#!/bin/bash
# runs/goaltb.sh WEIGHTS PLY TAG G K POOL...: from each pool of entry boards of the blocks game (G, K), the share of
# games that make the goal merge and the share that make it clean (Geo::clean), for the player with every solved
# frame of tag f94 (as runs/tbplay.sh). One line per pool in eval/goal.txt. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; PLY=$2; TAG=$3; G=$4; K=$5; shift 5
# order: the level 9 frame, the chained frames (tag f94ch), then the other frames of tag f94 (level 8 before level 7)
TB=""; for d in $M/tb/f94_*_g9_*.pol.done $M/tb/f94ch_*.pol.done $M/tb/f94_*_g8_*.pol.done $M/tb/f94_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); n=${n#f94ch_}; s=runs/tbspec/${n#f94_}.txt; [ -f "$s" ] || s=runs/tbspec/$n.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done
for POOL in "$@"; do N=$(( $(stat -c %s "$POOL") / 8 )); B=$(basename "$POOL" .bin)
  target/release/luck "$W" 8x6 $N 7 "$PLY" --pool "$POOL" --lazy --goal $G:$K --out eval/luck_goal_${TAG}_${B}_tb.txt $TB > /dev/null || exit 1
  python3 - "$B" "$TAG" "eval/luck_goal_${TAG}_${B}_tb.txt" >> eval/goal.txt <<'PY'
import sys,math
r=[l.split() for l in open(sys.argv[3]) if l.strip() and l[0].isdigit()]
n=len(r); p=sum(int(x[0]) for x in r)/n; c=sum(int(x[1]) for x in r)/n
print('%s | frames | %s | goal merge made by %.2f%% +- %.2f of %d games (plain count) | clean goal merge %.2f%% +- %.2f'%(sys.argv[1],sys.argv[2],100*p,100*math.sqrt(p*(1-p)/n),n,100*c,100*math.sqrt(c*(1-c)/n)))
PY
done
tail -6 eval/goal.txt
