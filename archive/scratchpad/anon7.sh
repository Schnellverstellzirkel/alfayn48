#!/bin/bash
# anon7.sh: the anonymous free table of the rung of the 128 with the home condition, asked first, against the player, from the arrival boards.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 3 4 5; do
  tr=""; [ $s = 3 ] && tr="--trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7_A_3_trace.bin"
  bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7_A_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin $tr | tail -1
  tr=""; [ $s = 3 ] && tr="--trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7_B_3_trace.bin"
  bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7_B_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --blkmask /mnt/steamlibrary/g2048math/blk/anon7h --blkfirst $tr | grep -E "blkmask|games" | tail -2
done
