#!/bin/bash
# k11.sh: the table before the 2048 with one-move excursions (st11k) against st11j, from the boards at 28928, full games.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 51 52 53 54; do
  tr=""; [ $s = 51 ] && tr="--trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/k11_A_51_trace.bin"
  bash runs/player.sh 1945 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/k11_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_28928.bin $tr | tail -1
  tr=""; [ $s = 51 ] && tr="--trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/k11_B_51_trace.bin"
  PLAYER_CONF=runs/player_k.conf bash runs/player.sh 1945 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/k11_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_28928.bin $tr | tail -1
done
