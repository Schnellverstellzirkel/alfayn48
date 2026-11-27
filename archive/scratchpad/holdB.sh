#!/bin/bash
# hold my new jobs above 2 GB private while techniques agent B's 23 GB job waits or runs; then resume the rule arms and the --form chain
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
big() { python3 runs/q.py status | grep -E "^  tech" | grep -v "done\|failed" | grep -E "(2[0-9]|1[5-9]) GB" ; }
t0=$(date +%s)
until [ -n "$(big)" ] || [ $(( $(date +%s) - t0 )) -gt 1800 ]; do sleep 20; done
while [ -n "$(big)" ]; do sleep 30; done
echo "- Networks agent $(date +%H:%M): techniques agent B's large job is gone from the planner; my rule arms and the --form chain resume." >> JOURNAL.md
until [ -s $S/formbuild.ok ]; do sleep 20; done
nohup bash $S/formrun.sh > $S/formrun.log 2>&1 &
sleep 5
nohup bash $S/ruleloop6.sh >/dev/null 2>&1 &
