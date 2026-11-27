#!/bin/bash
# seed pairs 11 to 20: rule arm on the flight after its base arm; tally journalled after each pair; stops at plain error 0.3 or seed 20.
# Waits use result files only (no pgrep -f).
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 11 12 13 14 15 16 17 18 19 20; do
  [ -e $S/pairstop ] && exit 0
  until grep -q "base seed $sd:" $S/wpn_base_$sd.txt 2>/dev/null; do sleep 60; done
  if [ $sd = 11 ]; then until grep -q "rule seed 11:" $S/wpn_rule_11.txt 2>/dev/null; do sleep 60; done
  else FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin; fi
  grep -q "rule seed $sd:" $S/wpn_rule_$sd.txt || { echo "- Networks agent $(date +%H:%M): rule arm of seed $sd failed, see wpn_rule_$sd.txt" >> JOURNAL.md; continue; }
  T=$(python3 $S/tally.py)
  echo "- Networks agent $(date +%H:%M): whole-player pair, $(echo "$T" | head -1). $(echo "$T" | tail -1)." >> JOURNAL.md
  e=$(echo "$T" | tail -1 | sed 's/.*plain paired [-+][0-9.]* +- \([0-9.]*\).*/\1/')
  python3 -c "import sys; sys.exit(0 if float('$e') <= 0.3 else 1)" && { touch $S/pairstop; echo "- Networks agent $(date +%H:%M): the plain error reached $e, the seed pairs stop." >> JOURNAL.md; exit 0; }
done
