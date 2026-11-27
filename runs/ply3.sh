#!/bin/bash
# Search in the training loop (journal 2026-11-10): fine-tune the late stage of the best network while the learner
# plays the late stage by a 3-ply search. Usage: ply3.sh NAME RATE_PER_WEIGHT SECONDS SNAPS GAMES [VAR=VALUE ...]
# The run starts from combo_w64b unless weights/NAME.bin exists. Warm-up and baseline windows come from the VARs.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; RATE=$2; SECS=$3; SNAPS=$4; GAMES=$5; shift 5
[ -f weights/$NAME.bin ] || cp /mnt/steamlibrary/g2048math/combo_w64b.bin weights/$NAME.bin
env G2048_PLY3=1 G2048_RESTART=0.9 G2048_RESTART2=1.0 "$@" G2048_NET=8x6 G2048_W64=1 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS $GAMES 0.000000000001 >> runs/$NAME.log 2>&1
