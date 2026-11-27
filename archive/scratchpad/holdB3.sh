#!/bin/bash
# after B's large job has started and left the planner: the rule arms still open (16, 20, 19), then the --form chain
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
big() { python3 runs/q.py status | grep -E "^  tech" | grep -v "done\|failed" | grep -E "23 GB|2[0-9]\.[0-9] GB cap|23 GB cap" ; }
until [ -n "$(big)" ]; do sleep 20; done
while [ -n "$(big)" ]; do sleep 30; done
echo "- Networks agent $(date +%H:%M): techniques agent B's large job has left the planner; my flight jobs resume (open rule arms, then the --form chain)." >> JOURNAL.md
while ps -eo cmd | grep -q "^bash $S/nowloop.sh"; do sleep 30; done
for sd in 16 20 19; do
  grep -q "rule seed $sd:" $S/wpn_rule_$sd.txt 2>/dev/null && continue
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done
bash $S/formrun.sh > $S/formrun.log 2>&1
