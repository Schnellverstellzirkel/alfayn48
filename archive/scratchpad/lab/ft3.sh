#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src; V=$D/games_opt.tsv; H4=$D/games_4.tsv; MID=$D/mid/games_8.tsv; F=$D/forced/games_8.tsv; O=$L/games.tsv; P=$D/fw_8_1e5.bin
for d in 0 1; do export DRAW=$d; for n in 1e3 1e4; do
  python3 $L/fit4.py $D/fw_mA_${n}_$d.bin $P $n 0.03 3 $H4:5/12 $F:5/12 $O:1/6
  python3 $L/fit4.py $D/fw_mB_${n}_$d.bin $P $n 0.03 3 $H4:0.375 $V:5/120 $F:5/12 $O:1/6
done; python3 $L/fit4.py $D/fw_mE_1e3_$d.bin $P 1e3 0.03 3 $V:5/12 $F:5/12 $O:1/6; done
until grep -q "^exit" $D/mid/gen.log 2>/dev/null; do sleep 10; done
for d in 0 1; do export DRAW=$d; for n in 1e3 1e4; do
  python3 $L/fit4.py $D/fw_mC_${n}_$d.bin $P $n 0.03 3 $MID:5/12 $F:5/12 $O:1/6
  python3 $L/fit4.py $D/fw_mD_${n}_$d.bin $P $n 0.03 3 $MID:0.375 $V:5/120 $F:5/12 $O:1/6
done; done
