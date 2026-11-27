#!/bin/bash
# score.sh FILE PLY...: the search score of each direction on the boards of FILE, f94, at each depth
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_LOADFROM=31744
F=$1; shift
for p in "$@"; do t0=$(date +%s); $S/luck_sc2 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 0 1 $p --score $F 2>/dev/null > ${F%.txt}_p$p.txt; echo "ply $p: $(( $(date +%s) - t0 )) s, $(wc -l < ${F%.txt}_p$p.txt) lines"; done
