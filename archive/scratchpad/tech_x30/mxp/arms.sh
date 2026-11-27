#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
for S in 16384 24576 30720; do for m in tab so; do runs/qrun.sh tech 1 3 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/arm.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/pool${S}x3.bin p${S}_$m $m > /dev/null 2>&1 & done; done; wait
