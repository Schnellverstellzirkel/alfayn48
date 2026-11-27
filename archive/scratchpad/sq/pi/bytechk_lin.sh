#!/bin/bash
# bytechk_lin.sh (Lean 2026-11-27): --exitval lin against sums1 and sums on a small top solve of st11k (--smin 30784), by --vsum.
# A: lin with 3-field bands = sums1 with the same file; B: lin with zero coefficients on every band = plain sums.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; PI=/mnt/steamlibrary/g2048math/lean_pi
T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/st11k
A="--target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.32"
run() { $T/blkud 6 $B/arr.bin --arrin $B/arr.bin --smin 30784 $A --u16 --outv 0 --exitval $1 --eps 0.0002 --vsum 2>&1 | grep -iE "vsum|checksum|exit values|states solved|panic|rror" | tr '\n' ' '; echo; }
for m in sums1:$PI/bands1.txt lin:$PI/bands1.txt sums:$PI/bands1.txt lin:$S/pi/bands1_lin0.txt lin:$PI/lin1.txt; do echo "== $m"; run $m; done
