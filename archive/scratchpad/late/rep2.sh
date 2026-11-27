#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
N=$(( $(stat -c %s $1) / 8 ))
PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/tgt_lean/release/luck bash runs/player.sh $N $3 $2 $1 --pafter > ${2%.out}.txt 2>&1
echo "exit $?" >> ${2%.out}.txt
