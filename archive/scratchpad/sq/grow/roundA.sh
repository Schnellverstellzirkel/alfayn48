#!/bin/bash
# round part A: L5 with the old and the new blkud (byte check of the v2 cut), then L4 and L3
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/grow/r1; T=/mnt/steamlibrary/g2048math/tgt_lean/release
bash $S/grow/solve_levels.sh $R $T/blkud_pre_v2cut 5; mv $R/keep9999v_L5.bin $R/old_keep9999v_L5.bin; mv $R/bag_L5.bin $R/old_bag_L5.bin
bash $S/grow/solve_levels.sh $R $T/blkud 5
cmp $R/keep9999v_L5.bin $R/old_keep9999v_L5.bin && cmp $R/bag_L5.bin $R/old_bag_L5.bin && echo "v2 cut: L5 outputs byte-identical" && rm $R/old_keep9999v_L5.bin $R/old_bag_L5.bin
bash $S/grow/solve_levels.sh $R $T/blkud 4 3
