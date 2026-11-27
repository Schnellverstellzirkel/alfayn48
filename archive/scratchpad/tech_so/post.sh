#!/bin/bash
# techniques agent A: after the forced step-out on deaths 5 and 14, the whole player with layers on against layers off (--layoff), 200 paired games each, to a tile-sum gain of 400.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_so
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
for n in 5 14; do
  runs/player.sh 200 9 $D/post${n}_on.out $S/tech_po$n.bin --pstop 400 > $D/post${n}_on.txt 2>&1
  runs/player.sh 200 9 $D/post${n}_off.out $S/tech_po$n.bin --pstop 400 --layoff 0:1000000 > $D/post${n}_off.txt 2>&1
  echo "death $n: layers on $(awk '{w+=$1} END{print w"/"NR}' $D/post${n}_on.out), layers off $(awk '{w+=$1} END{print w"/"NR}' $D/post${n}_off.out)"
  python3 runs/luckfit.py $D/post${n}_off.out $D/post${n}_on.out --pair 2>&1 | tail -1
done
