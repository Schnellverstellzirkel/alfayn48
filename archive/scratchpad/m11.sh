#!/bin/bash
# m11.sh: the table before the 2048 with the off-home value 0.75 (st11m) against st11j (0.5), from the boards at 28928. Arm A = k11_A files.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 51 52 53 54; do PLAYER_CONF=runs/player_m.conf bash runs/player.sh 1945 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/m11_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_28928.bin | tail -1; done
