#!/bin/bash
# architecture agent 2026-11-25: uni6x mask store test from data's holdout arrivals at 30720 (5,634 boards), live conf, luck_cs12.
# u6arm.sh NAME MODE CUT [GAMES]: MODE chk (uni6x played, store compared) or play (store in uni6x's place); CUT 9999 or 999.
# 8,192 games = seed 75 on all 5,634 boards + seed 76 on the first 2,558, in chunks of 250 with --first (one fresh process each).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; P=$O/u6_entry_holdout.bin
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; name=$1; mode=$2; cut=$3; G=${4:-8192}
export G2048_MSTORE=$A/u6m_$cut.cs:3; [ $mode = chk ] && export G2048_MSCHECK=1
rm -f "${A:?}/u6_$name.out"; t0=$(date +%s); left=$G
for seed in 75 76; do n=$(( seed == 75 ? 5634 : 2558 )); [ $left -lt $n ] && n=$left; left=$(( left - n ))
  for ((k = 0; k < n; k += 250)); do c=$(( n - k < 250 ? n - k : 250 ))
    PLAYER_BIN=$A/luck_cs12 runs/player.sh $c $seed $A/u6_${name}_${seed}_$k.out $P --first $k > /dev/null || { echo "$name seed $seed chunk $k FAILED"; tail -3 $A/u6_${name}_${seed}_$k.log; exit 3; }
    cat $A/u6_${name}_${seed}_$k.out >> $A/u6_$name.out; done
  echo "$name seed $seed: $n games, $(( $(date +%s) - t0 )) s so far | $(grep -h 'luck | memory' $A/u6_${name}_${seed}_0.log | cut -c15-100)"; done
grep -h "G2048_MSTORE" $A/u6_${name}_*.log | grep -v "boards," | python3 -c "
import sys, re
t = None
for l in sys.stdin:
    x = [int(v) for v in re.findall(r'(?<![\w.])\d+(?![\w.])', l.split(':', 1)[1])]
    t = x if t is None else [a + b for a, b in zip(t, x)]
print('$name totals: same set, another set, store only, not held, held without a set, neither =', t)"
echo "$name: $(wc -l < $A/u6_$name.out) games, $(( $(date +%s) - t0 )) s"; python3 runs/luckfit.py $A/u6_$name.out --line
