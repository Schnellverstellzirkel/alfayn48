#!/bin/bash
# TD(lambda) on the late stage (kernels/td.cu `LAMBDA`): the settings of phase 2 of runs/s2oi.sh, start = a copy of START.
# The control is the s2oi run itself over the same clock time (runs/s2oi_p2.log).
# Usage: lam.sh NAME START RATE_PER_WEIGHT LAMBDA SECONDS SNAPS [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; RATE=$3; LAM=$4; SECS=$5; SNAPS=$6; shift 6
[ -f weights/$NAME.bin ] || cp $START weights/$NAME.bin
env "$@" G2048_LAMBDA=$LAM G2048_NET=8x6 G2048_W64=1 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 0.000000000001 >> runs/$NAME.log 2>&1
