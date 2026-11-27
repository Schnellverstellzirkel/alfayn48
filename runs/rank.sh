#!/bin/bash
# The 1-ply learner imitates its own 2-ply search by a rank update (kernels/td.cu RANK, MATH.md Lemma 85).
# The game is 1-ply. Where the 2-ply move differs from the 1-ply move, the value of the 2-ply move is raised (UP) and
# the value of the 1-ply move is lowered (DOWN) until the 1-ply margin of the pair equals its 2-ply margin.
# The log's last column counts the boards where the two moves differ. After the warm-up every game is a restart from
# the pool, so runs/liverate.py gives the live conversion of the 1-ply player.
# Usage: rank.sh NAME START RATE_PER_WEIGHT SECONDS SNAPS GAMES UP,DOWN,T [VAR=VALUE ...]
#   G2048_RANKONLY=1: no TD update. Weights are f32 unless G2048_W64=1 is passed.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; RATE=$3; SECS=$4; SNAPS=$5; GAMES=$6; RK=$7; shift 7
[ -f weights/$NAME.bin ] || cp $START weights/$NAME.bin
env G2048_RESTART=0.9 G2048_RESTART2=1.0 G2048_WARMUP=120 G2048_BASELINE=180 "$@" G2048_RANK=$RK G2048_NET=8x6 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS $GAMES 0.000000000001 >> runs/$NAME.log 2>&1
