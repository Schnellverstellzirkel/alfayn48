#!/bin/bash
# runs/speed_split.sh N SEED PREFIX SUM M POOL [extra luck arguments]: the whole player measured in two stages.
# Stage A: N games of runs/player.sh from POOL, stopped at the first board with a tile sum of SUM or more (luck --dump).
# Stage B: M games from every arrival board of stage A, with other seeds (the arrival pool with every board M times).
# The estimate of a game is (arrived) x (mean of its M continuations): its mean is the win rate of the whole game, and
# the last stage, where most games are lost, is played M times for a small part of the cost of a game.
# runs/speed_splitfit.py PREFIX prints the luck-adjusted rate, its error bar and what a game is worth at equal cost.
# Files: PREFIX_a.out, PREFIX_a.pool(.idx), PREFIX_b.pool, PREFIX_b.out. No change to luck or to the player.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
N=$1; SEED=$2; P=$3; SUM=$4; M=$5; POOL=$6; shift 6
bash runs/player.sh $N $SEED ${P}_a.out $POOL --dump $SUM ${P}_a.pool "$@" | tail -1 || exit 3
[ -s ${P}_a.pool ] || { echo "split: no arrival board"; exit 3; }
python3 -c "
import numpy as np, sys
b = np.fromfile('${P}_a.pool', dtype=np.uint64); np.repeat(b, $M).tofile('${P}_b.pool.new'); print('split: %d arrival boards, %d continuations' % (len(b), len(b) * $M))" || exit 3
mv ${P}_b.pool.new ${P}_b.pool
NB=$(( $(stat -c %s ${P}_b.pool) / 8 ))
# SPLIT_BTRACE=1 (with a build of luck whose --trace writes the afterstates): the boards of stage B in PREFIX_b.trace
bash runs/player.sh $NB $(( SEED + 1000003 )) ${P}_b.out ${P}_b.pool "$@" ${SPLIT_BTRACE:+--trace ${P}_b.trace} | tail -1 || exit 3
python3 "$(dirname "$(readlink -f "$0")")/speed_splitfit.py" $P $M
