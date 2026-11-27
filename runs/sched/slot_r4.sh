#!/bin/bash
# scheduling agent 2026-11-21: the architecture agent's 10-minute card slot, after its CPU reference r4check (job speed_1121_131540_2074440)
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh speed 2 13 --gpu 6800 --shared f94:6 --value 55 --after speed_1121_131540_2074440 -- bash -c 'echo "slot start $(date +%T)"; exec bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4slot.sh $(( $(date +%s) + 600 ))' > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4slot.log 2>&1
echo "slot exit $? at $(date +%T)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4slot.log
