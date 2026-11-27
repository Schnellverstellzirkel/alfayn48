#!/bin/bash
# l512.sh: the table of the last 512 with every smaller tile free, asked first, from the arrival boards. Arm A = anon7_A files.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 3 4 5; do PLAYER_CONF=runs/player_512.conf bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/l512_B_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1; done
