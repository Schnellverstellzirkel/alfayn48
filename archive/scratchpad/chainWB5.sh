#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
for sd in 4 5; do runs/qrun.sh net 2 10 --membound --shared f94:6 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wps.sh base $sd 1000 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin cpu > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpsx_base_$sd.log 2>&1; done
