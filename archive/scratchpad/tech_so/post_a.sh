#!/bin/bash
# arm (a): the original board, the whole player plays the table's move and goes on (200 games, seed 9, to a tile-sum gain of 400)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_so
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
for n in 5 14; do runs/player.sh 200 9 $D/posta${n}.out $S/tech_pa$n.bin --pstop 400 > $D/posta${n}.txt 2>&1
  echo "death $n: table move (a) $(awk '{w+=$1} END{print w"/"NR}' $D/posta${n}.out)"; done
