#!/bin/bash
# scheduling agent 2026-11-21 14:23: the architecture agent's 25-minute card slot (r4flight.sh, FLIGHT 256 then 512), value 55:
# after the networks GPU jobs (56), before the CPU heavy jobs (50). UNTIL = its own start + 1500 s.
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh speed 2 11 --gpu 6800 --shared f94:6 --value 55 -- bash -c 'echo "slot start $(date +%T)"; exec bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4flight.sh $(( $(date +%s) + 1500 ))' > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4flight.log 2>&1
echo "slot exit $? at $(date +%T)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/r4flight.log
