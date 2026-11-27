#!/bin/bash
# gaploop.sh: one 10-minute GPU gap per hour (gap.sh sets the marker, waits for my flight run to end, announces, frees the GPU)
while true; do sleep 3600; bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gap.sh; done
