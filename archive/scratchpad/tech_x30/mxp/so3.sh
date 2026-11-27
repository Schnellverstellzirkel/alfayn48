#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
for j in 00 01 02; do runs/qrun.sh tech 1 3 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/search.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/tabsel_part$j /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/tabsel_part$j.so > /dev/null 2>&1 & done; wait
