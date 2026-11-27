#!/bin/bash
# l512b.sh: from the 3,567 boards with the 512 just made (exact value of last512 known on each: mean 0.8456), the player against the player with last512 first.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 11 12 13; do
  bash runs/player.sh 3567 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/l512b_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_512made.bin | tail -1
  PLAYER_CONF=runs/player_512.conf bash runs/player.sh 3567 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/l512b_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_512made.bin | tail -1
done
