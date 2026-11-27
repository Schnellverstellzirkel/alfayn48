#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src
for n in 1e3 1e4; do for e in 0.01 0.03 0.1; do for d in 0 1; do
  DRAW=$d python3 $L/fit4.py $D/fw_ft_${n}_${e}_$d.bin $D/fw_8_1e5.bin $n $e 3 $D/games_opt.tsv:1/3 $D/forced/games_8.tsv:1/3 $L/games.tsv:1/3
done; done; done
