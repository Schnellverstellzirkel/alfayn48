#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src; F=$D/forced/games_8.tsv
for n in 1e3 1e4; do for d in 0 1; do
  export DRAW=$d
  python3 $L/fit3.py $D/fw_of_${n}_$d.bin $n $D/games_opt.tsv $F
  python3 $L/fit3.py $D/fw_o8_${n}_$d.bin $n $D/games_opt.tsv $D/games_8.tsv
  python3 $L/fit3.py $D/fw_of8_${n}_$d.bin $n $D/games_opt.tsv $F $D/games_8.tsv
  python3 $L/fit3.py $D/fw_f_${n}_$d.bin $n $F
  [ $d = 1 ] && python3 $L/fit3.py $D/fw_opt_${n}_1.bin $n $D/games_opt.tsv
done; done
