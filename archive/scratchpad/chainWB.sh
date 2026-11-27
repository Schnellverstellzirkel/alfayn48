#!/bin/bash
# CPU base arms of the whole player (3-ply, no depth rule), after the CPU smoke
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q "smk_cpu seed 3:" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wp_smk_cpu.log 2>/dev/null; do sleep 20; done
runs/qrun.sh net 2 13 --membound -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wp.sh base 3 3686 /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin cpu > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wp_base_3.log 2>&1
runs/qrun.sh net 2 13 --membound -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wps.sh base 3 1000 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin cpu > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wps_base_3.log 2>&1
