#!/bin/bash
# stk.sh: from the 16384 pool, 4,096 games per seed, paired. O = the player without sq8y (the player of 2026-11-16 evening),
# A = the player (with sq8y), S = the stack (st11k and uni6x in place of st11j and uni6b).
cd /home/amipo/workspace/Glass-of-water/g2048
for s in 7 8; do
  bash runs/player.sh 4096 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/stk_A_$s.out /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin | tail -1
  PLAYER_CONF=runs/player_stack.conf bash runs/player.sh 4096 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/stk_S_$s.out /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin | tail -1
  PLAYER_DROP=sq8y bash runs/player.sh 4096 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/stk_O_$s.out /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin | tail -1
done
