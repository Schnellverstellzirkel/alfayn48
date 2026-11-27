#!/bin/bash
# CEGAR step 1, selective: base key 2, list the base classes read at exception states, then refine only those
P=""; for c in 7 6 5 4; do P="$P 0:8,1:7,2:6,3:5,$c:4"; done
RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=11 MINI_XOUT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/x11_g4.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep "looks up\|alone\|written"
for b in 1 2 4 8 16 32 64 128; do echo "bits $b at exception classes"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_RULE=11 MINI_BITS=$b MINI_XIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/x11_g4.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P | grep "looks up\|alone"; done
