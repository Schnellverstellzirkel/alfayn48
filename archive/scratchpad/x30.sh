#!/bin/bash
# x30.sh: the endgame table from 30720 with excursions (uni6x) and the plain one with cap 80 (uni6p) in place of uni6b, from the boards at 30720.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 61 62 63 64; do
  bash runs/player.sh 1913 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/x30_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_30720.bin | tail -1
  PLAYER_CONF=runs/player_x.conf bash runs/player.sh 1913 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/x30_X_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_30720.bin | tail -1
  PLAYER_CONF=runs/player_p.conf bash runs/player.sh 1913 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/x30_P_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_30720.bin | tail -1
done
