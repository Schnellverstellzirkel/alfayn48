#!/bin/bash
# rep.sh POOL OUT SEED: our player from the afterstates, games stopped at a tile sum 2048 above the start
cd /home/amipo/workspace/Glass-of-water/g2048
N=$(( $(stat -c %s $1) / 8 ))
PLAYER_FLIGHT=0 bash runs/player.sh $N $3 $2 $1 --pafter --pstop 2048 > ${2%.out}.txt 2>&1
echo "exit $?" >> ${2%.out}.txt
