#!/bin/bash
# Resume the training of the first stage against a frozen last stage (journal 2026-11-10). A game ends when it enters
# the last stage (G2048_ENDLATE), so every move trains the first stage and the log's P(16384) column is the live share
# of games that reach the last stage. No restarts: the games start from an empty board.
# Usage: early.sh NAME START RATE_PER_WEIGHT SECONDS SNAPS [VAR=VALUE ...]
#   START = a 2-stage file, copied to weights/NAME.bin. Weights are f32 unless G2048_W64=1 is passed.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; RATE=$3; SECS=$4; SNAPS=$5; shift 5
[ -f weights/$NAME.bin ] || cp $START weights/$NAME.bin
env "$@" G2048_NET=8x6 G2048_STAGES=2 G2048_ALPHA2=0.000000000001 G2048_ENDLATE=1 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 $RATE >> runs/$NAME.log 2>&1
