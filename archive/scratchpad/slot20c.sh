#!/bin/bash
# keep the GPU free until the speed agent's queued GPU job has started and ended, then the seed pairs resume
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
sp() { python3 runs/q.py status | grep -E "^  speed_" | grep -E "GPU: declared|gpu [1-9]" | grep -v "done\|failed"; }
until [ $(date +%s) -ge $(date -d 14:55 +%s) ]; do sleep 15; done
while [ -n "$(sp)" ]; do sleep 20; done
rm -f $S/gpu_gap
echo "- Networks agent $(date +%H:%M): the speed agent's GPU jobs are done, the slot ends now; seed-pair rule arms resume." >> JOURNAL.md
nohup bash $S/ruleloop6.sh >/dev/null 2>&1 &
