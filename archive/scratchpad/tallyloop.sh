#!/bin/bash
# journal the tally after each completed pair (12 to 20); stop the pairs at plain error 0.3
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 12 13 14 15 16 17 18 19 20; do
  until grep -q "base seed $sd:" $S/wpn_base_$sd.txt 2>/dev/null && grep -q "rule seed $sd:" $S/wpn_rule_$sd.txt 2>/dev/null; do [ -e $S/pairstop ] && exit 0; sleep 60; done
  T=$(python3 $S/tally.py)
  echo "- Networks agent $(date +%H:%M): whole-player pair, $(echo "$T" | head -1). $(echo "$T" | tail -1)." >> JOURNAL.md
  e=$(echo "$T" | tail -1 | sed 's/.*plain paired [-+][0-9.]* +- \([0-9.]*\).*/\1/')
  python3 -c "import sys; sys.exit(0 if float('$e') <= 0.3 else 1)" && { touch $S/pairstop; echo "- Networks agent $(date +%H:%M): the plain error reached $e, the seed pairs stop." >> JOURNAL.md; exit 0; }
done
