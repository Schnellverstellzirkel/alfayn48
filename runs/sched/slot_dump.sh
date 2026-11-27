#!/bin/bash
# scheduling agent 2026-11-21 15:44: the architecture agent's 6-minute card slot (r4dump.sh: 100 rung-4 games with a node dump,
# then the step bench), value 55, after the networks GPU jobs (56). UNTIL = its own start + 360 s.
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh speed 2 11 --gpu 6800 --shared f94:6 --value 55 -- bash -c 'echo "slot start $(date +%T)"; exec bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4dump.sh $(( $(date +%s) + 360 ))' > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4dump.log 2>&1
echo "slot exit $? at $(date +%T)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4dump.log
