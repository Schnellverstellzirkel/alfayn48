#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src; M=$D/games_opt.tsv; F=$D/forced/games_8.tsv; O=$L/games.tsv
for d in 0 1; do export DRAW=$d
  for n in 1e3 1e4; do
    python3 $L/fit4.py $D/fw_sh0_${n}_$d.bin $D/fw_8_1e5.bin $n 0.03 3 $M:1/2 $F:1/2
    python3 $L/fit4.py $D/fw_sh1_${n}_$d.bin $D/fw_8_1e5.bin $n 0.03 3 $O:1
  done
  python3 $L/fit4.py $D/fw_sh6_1e4_$d.bin $D/fw_8_1e5.bin 1e4 0.03 3 $M:5/12 $F:5/12 $O:1/6
  python3 $L/fit4.py $D/fw_sh2_1e4_$d.bin $D/fw_8_1e5.bin 1e4 0.03 3 $M:1/4 $F:1/4 $O:1/2
done
