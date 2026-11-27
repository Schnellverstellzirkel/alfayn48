#!/bin/bash
# sq31.sh: the squeeze table with excursions (sq8y) asked before uni8q, from the arrival boards at 31744.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 3 4 5; do
  bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq31_A_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1
  PLAYER_CONF=runs/player_sq.conf bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq31_B_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1
done
