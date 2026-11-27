#!/bin/bash
# pre16.sh: the unit "make a 2048 beside three parked tiles" (table st11j read through the relabelling) on the boards with
# 8192 4096 2048 parked, before the 16384. Success = a 16384 on the board. Arm A: the player. Arm B: the player + the unit.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 1 2 3 4 5 6 7 8; do
  bash runs/player.sh 1013 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pre16_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_14592.bin --stoptile 14 | tail -1
  bash runs/player.sh 1013 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pre16_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_14592.bin --stoptile 14 --umaskrel /mnt/steamlibrary/g2048math/blk/st11j | grep -E "umaskrel|games" | tail -2
done
