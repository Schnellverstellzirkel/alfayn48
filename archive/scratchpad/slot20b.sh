#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ $(date +%s) -ge $(date -d 14:55 +%s) ]; do sleep 15; done
while python3 runs/q.py status | grep -q "^  speed_.*GPU"; do sleep 15; done
rm -f $S/gpu_gap
nohup bash $S/ruleloop6.sh >/dev/null 2>&1 &
