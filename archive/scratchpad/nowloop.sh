#!/bin/bash
# rules 16, 20, 19 on the flight one at a time while A's 12 GB solve runs; once it has ended, nothing new until B's 23 GB job has started
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
st() { python3 runs/q.py status | grep -E "^  tech" | grep -v "done\|failed"; }
for sd in 16 20 19; do
  grep -q "rule seed $sd:" $S/wpn_rule_$sd.txt 2>/dev/null && continue
  st | grep -q "12 GB\|1[0-9]\.[0-9] GB cap\|12 GB cap" || { echo "- Networks agent $(date +%H:%M): A's solve has ended; my flight jobs wait until B's job has started (rule $sd next)." >> JOURNAL.md; exit 0; }
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done
