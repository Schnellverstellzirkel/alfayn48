#!/bin/bash
# anon7c.sh: the free table of the rung of the 128 asked first, only on boards whose large tiles are exactly 16384 to 256. Arm A = anon7_A files.
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 3 4 5; do
  tr=""; [ $s = 3 ] && tr="--trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7c_B_3_trace.bin"
  bash runs/player.sh 3686 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon7c_B_$s.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --blkmask /mnt/steamlibrary/g2048math/blk/anon7h --blkfirst --blkchain $tr | grep -E "blkmask|games" | tail -2
done
