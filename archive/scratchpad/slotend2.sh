#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
until [ $(date +%s) -ge $(date -d 11:38 +%s) ]; do sleep 15; done
while python3 runs/q.py status | grep -q "^  speed_.*GPU"; do sleep 15; done
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+6 min' +%H:%M) for the speed agent's v19 cache bench (my rule arms wait)." >> JOURNAL.md
sleep 360
while python3 runs/q.py status | grep -q "^  speed_.*GPU"; do sleep 15; done
rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
nohup bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/baseloop.sh >/dev/null 2>&1 &
