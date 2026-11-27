#!/bin/bash
# gap.sh: ten minutes of free GPU for the speed agent: my flight runs wait while the marker file exists (a run in progress finishes first)
cd /home/amipo/workspace/Glass-of-water/g2048
touch /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 10; done
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+10 minutes' +%H:%M) (my flight runs wait)." >> JOURNAL.md
sleep 600; rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
