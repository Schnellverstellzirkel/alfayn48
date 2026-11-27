#!/bin/bash
sleep 420
while pgrep -f "speed_1120_112853" >/dev/null || python3 /home/amipo/workspace/Glass-of-water/g2048/runs/q.py status | grep -q "^  speed_.*GPU"; do sleep 20; done
rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
cd /home/amipo/workspace/Glass-of-water/g2048; nohup bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/baseloop.sh >/dev/null 2>&1 &
