#!/bin/bash
# runs/speed_split.sh N SEED PREFIX SUM M POOL [extra luck arguments]: the whole player measured in two stages.
# Stage A: N games of runs/player.sh from POOL, stopped at the first board with a tile sum of SUM or more (luck --dump).
# Stage B: M games from every arrival board of stage A, with other seeds (the arrival pool with every board M times).
# The estimate of a game is (arrived) x (mean of its M continuations): its mean is the win rate of the whole game, and
# the last stage, where most games are lost, is played M times for a small part of the cost of a game.
# runs/speed_splitfit.py PREFIX M prints the luck-adjusted rate, its error bar and what a game is worth at equal cost.
# Two players: run both with the same N, SEED, SUM, M and POOL (PLAYER_CONF, PLAYER_DROP, PLAYER_BIN choose the player,
# as for runs/player.sh; since 2026-11-20 00:55 player.sh plays on the GPU flight: declare --gpu 6800 in runs/qrun.sh
# or set PLAYER_FLIGHT=0 for the CPU path), then `runs/speed_splitfit.py PREFIX1 M --pair PREFIX2` prints the paired difference.
# Measured choice (SPEED.md, 2026-11-18): SUM = 31744, M = 6 from the 16384 pool.
# SPLIT_BCOL=1: one more luck column for the continuations (the win network one tile deeper, in bands of 128 of the
# tile sum, on the GPU, about 8 s for 4,400 continuations). It needs luck with --tracex (runs/speed_apply_tracex.py)
# and target/release/luckcol (or LUCKCOL_BIN). The fit then takes it with --bsuffix _b_v2.fcol.
# Files: PREFIX_a.out, PREFIX_a.pool(.idx), PREFIX_b.pool, PREFIX_b.out (PREFIX_b.trace, PREFIX_b_v2.col, .fcol).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
N=$1; SEED=$2; P=$3; SUM=$4; M=$5; POOL=$6; shift 6
bash runs/player.sh $N $SEED ${P}_a.out $POOL --dump $SUM ${P}_a.pool "$@" | tail -1 || exit 3
[ -s ${P}_a.pool ] || { echo "split: no arrival board"; exit 3; }
python3 -c "
import numpy as np, sys
b = np.fromfile('${P}_a.pool', dtype=np.uint64); np.repeat(b, $M).tofile('${P}_b.pool.new'); print('split: %d arrival boards, %d continuations' % (len(b), len(b) * $M))" || exit 3
mv ${P}_b.pool.new ${P}_b.pool
NB=$(( $(stat -c %s ${P}_b.pool) / 8 ))
bash runs/player.sh $NB $(( SEED + 1000003 )) ${P}_b.out ${P}_b.pool "$@" ${SPLIT_BCOL:+--trace ${P}_b.trace --tracex} | tail -1 || exit 3
SUF=""
if [ -n "$SPLIT_BCOL" ]; then SPLIT_TR=${P}_b.trace; SPLIT_COL=${P}_b_v2.col; SPLIT_FCOL=${P}_b_v2.fcol; SPLIT_FINE=$SUM:128
  # the configuration of the player is read in a subshell (it sets the environment of the network, and names such as M)
  ( . "${PLAYER_CONF:-runs/player.conf}"
    G2048_HUGE=0 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock ${LUCKCOL_BIN:-target/release/luckcol} $SPLIT_TR ${SPLIT_W2:-weights/x19x.bin} $ARCH v2 $SPLIT_COL --fine $SPLIT_FINE $SPLIT_FCOL 2>&1 ) | grep "^luckcol" && SUF="--bsuffix _b_v2.fcol"
  rm -f $SPLIT_TR
fi
python3 "$(dirname "$(readlink -f "$0")")/speed_splitfit.py" $P $M $SUF
