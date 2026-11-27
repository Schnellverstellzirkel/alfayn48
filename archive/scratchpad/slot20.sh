#!/bin/bash
# after the trace run: 20-minute GPU slot for the speed agent, then the seed pairs resume (gpu_gap removed)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/tracedone.txt ]; do sleep 20; done
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+20 min' +%H:%M) for the speed agent's freeze card checks (my flight runs wait)." >> JOURNAL.md
sleep 1440
while python3 runs/q.py status | grep -q "^  speed_.*GPU"; do sleep 15; done
rm -f $S/gpu_gap
nohup bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ruleloop6.sh >/dev/null 2>&1 &
