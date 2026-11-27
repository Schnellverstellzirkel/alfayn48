#!/bin/bash
# k34.sh: st11k also as the relabelled layer, against the player, from the boards at 22784, full games.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 7 8; do
  PLAYER_CONF=runs/player_kk.conf bash runs/player.sh 2029 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/k34_K_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_22784.bin | tail -1
done
