#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_e26y_r1.log ]; do sleep 20; done
runs/qrun.sh net 1 18 --membound -- bash $S/tp4.sh losses 1000 3 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --losses > $S/tp4_losses.log 2>&1
