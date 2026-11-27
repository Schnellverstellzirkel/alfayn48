#!/bin/bash
# cas4play.sh (Lean 2026-11-27): play each plan's P4 0.1 mask from its 938 entries (8 plays each, P4 0.1, seed 1127), end boards
# checked against uni6x's list (dropstat maskplay); then the home end boards of all plans pooled in lean_sq/u6_end.bin.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; MK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/casmask
for V in ref a b c d; do $T/dropstat maskplay $MK/v$V $L/cas_v${V}_ent.bin 8 1127 0.1 $L/cas4m_$V.txt /mnt/steamlibrary/g2048math/blk/uni6x; done
cat $L/cas4m_{ref,a,b,c,d}.txt.bin > $L/u6_end.bin; ls -l $L/u6_end.bin
