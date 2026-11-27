#!/bin/bash
# GPU order: speed agent's card-check job (started and ended), then a 75-minute slot for the techniques agent's freeze readings (until its GPU job ends), then the seed pairs
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
gj() { python3 runs/q.py status | grep -E "^  $1_" | grep -E "GPU: declared|gpu [1-9]" | grep -v "done\|failed"; }
until [ $(date +%s) -ge $(date -d 14:55 +%s) ]; do sleep 15; done
while [ -n "$(gj speed)" ]; do sleep 20; done
echo "- Networks agent $(date +%H:%M): the speed agent's GPU jobs are done. GPU free for techniques until $(date -d '+75 min' +%H:%M) (freeze readings, tech_fjob1.sh). The seed pairs wait until that job ends." >> JOURNAL.md
until [ -n "$(gj tech)" ]; do sleep 20; done
while [ -n "$(gj tech)" ]; do sleep 30; done
rm -f $S/gpu_gap
echo "- Networks agent $(date +%H:%M): the techniques flight job ended; seed-pair rule arms resume." >> JOURNAL.md
nohup bash $S/ruleloop6.sh >/dev/null 2>&1 &
