#!/bin/bash
# runs/goalrun.sh WEIGHTS PLY TAG G K TABLE POOL...: from each pool of entry boards of the blocks game (G, K), the share
# of games that make the goal merge, for the network alone and with the exact table mixed in (--relax, lambda 200000).
# One line per pool and arm in eval/goal.txt. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
W=$1; PLY=$2; TAG=$3; G=$4; K=$5; T=$6; shift 6
for POOL in "$@"; do N=$(( $(stat -c %s "$POOL") / 8 )); B=$(basename "$POOL" .bin)
  ARMS="net mix"; [ "$T" = none ] && ARMS=net
  for ARM in $ARMS; do EX=""; [ $ARM = mix ] && EX="--relax $G:$K:$T:1:200000"
    target/release/luck "$W" 8x6 $N 7 "$PLY" --pool "$POOL" --lazy --goal $G:$K --out eval/luck_goal_${TAG}_${B}_$ARM.txt $EX > /dev/null || exit 1
    python3 - "$B" "$ARM" "eval/luck_goal_${TAG}_${B}_$ARM.txt" >> eval/goal.txt <<'PY'
import sys,math
r=[l.split() for l in open(sys.argv[3]) if l.strip() and l[0].isdigit()]
n=len(r); w=sum(int(x[0]) for x in r); p=w/n; c=sum(int(x[1]) for x in r)/n
print('%s | %s | %s | goal merge made by %.2f%% +- %.2f of %d games (plain count) | clean goal merge %.2f%% +- %.2f'%(sys.argv[1],sys.argv[2],sys.argv[3].split('_')[2],100*p,100*math.sqrt(p*(1-p)/n),n,100*c,100*math.sqrt(c*(1-c)/n)))
PY
  done
done
tail -8 eval/goal.txt
