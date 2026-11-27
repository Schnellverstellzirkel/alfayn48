#!/bin/bash
# rel34.sh: one unit for three stages. From the boards at 22784 (16384 4096 2048 parked and 256 more), full games.
# A: the player (st13c, st12i, st11j). B: st11j alone, read through the relabelling, in place of st13c and st12i.
# C: the player + st11j through the relabelling (it then also covers the part of each stage before the dedicated table).
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 7 8; do
  bash runs/player.sh 2029 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/rel34_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_22784.bin | tail -1
  PLAYER_DROP="st13c st12i" bash runs/player.sh 2029 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/rel34_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_22784.bin --umaskrel /mnt/steamlibrary/g2048math/blk/st11j | grep -E "umaskrel|games" | tail -2
  bash runs/player.sh 2029 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/rel34_C_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/first_22784.bin --umaskrel /mnt/steamlibrary/g2048math/blk/st11j | grep -E "umaskrel|games" | tail -2
done
