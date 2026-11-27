#!/bin/bash
# the exit valuer of the destination-split st11k build (blkud --exitval pipe:THIS): exits in uni6x's family at the "in" bands, others at the "out" bands, both times surv1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census
exec /mnt/steamlibrary/g2048math/tgt_lean/release/dropstat exitpipe /mnt/steamlibrary/g2048math/blk/uni6x ${XP_IN:-$S/bands_st11k_xin.txt} ${XP_OUT:-$S/bands_st11k_xout.txt}
