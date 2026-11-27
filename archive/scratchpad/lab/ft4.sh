#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src; MID=$D/mid/games_8.tsv; F=$D/forced/games_8.tsv; O=$L/games.tsv; P=$D/fw_8_1e5.bin
for d in 0 1; do export DRAW=$d; for n in 1e3 1e4; do
  python3 $L/fit4.py $D/fw_mF_${n}_$d.bin $P $n 0.03 3 $F:5/6 $O:1/6
  python3 $L/fit4.py $D/fw_mG_${n}_$d.bin $P $n 0.03 3 $MID:5/6 $O:1/6
done; done
