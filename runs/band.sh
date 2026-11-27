#!/bin/bash
# Split of the late stage by the tile sum (MATH.md Measurement 103, Lemma 104): boards whose largest tile is the 16384
# and whose tile sum is S or more get their own table. The third table starts as a copy of the second, so the start
# plays exactly like the 2-stage file. Stages 1 and 2 are frozen (base rate 1e-12, G2048_ALPHA2 is the rate of the
# last stage). 90% of the games restart from pooled boards taken when the tile sum first reaches S (G2048_POOLSUM).
# Usage: band.sh NAME START2 S RATE_PER_WEIGHT SECONDS SNAPS [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; S=$3; RATE=$4; SECS=$5; SNAPS=$6; shift 6
if [ ! -f weights/$NAME.bin ]; then
python3 - $START weights/$NAME.bin <<'PY'
import sys, numpy as np
w = np.fromfile(sys.argv[1], dtype=np.float32); h = w.size // 2
np.concatenate([w, w[h:]]).tofile(sys.argv[2])
PY
fi
env "$@" G2048_NET=8x6 G2048_STAGES=3 G2048_SUMSPLIT=$S G2048_POOLSUM=$S G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 0.000000000001 >> runs/$NAME.log 2>&1
