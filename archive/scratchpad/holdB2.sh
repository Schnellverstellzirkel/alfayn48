#!/bin/bash
# after techniques agent B's large job has run and left the planner (no timeout): rules 16, 20, 19 on the flight, then the --form chain
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
big() { python3 runs/q.py status | grep -E "^  tech" | grep -v "done\|failed" | grep -E "(2[0-9]|1[5-9]) GB" ; }
until [ -n "$(big)" ]; do sleep 20; done
while [ -n "$(big)" ]; do sleep 30; done
echo "- Networks agent $(date +%H:%M): techniques agent B's large job has left the planner. On the flight now: rule arms 16, 20 and 19, then the --form checks and readings (i) and (ii)." >> JOURNAL.md
for sd in 16 20 19; do
  grep -q "rule seed $sd:" $S/wpn_rule_$sd.txt 2>/dev/null && continue
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done
bash $S/formrun.sh > $S/formrun.log 2>&1
