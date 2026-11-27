#!/bin/bash
# Late stage split by empty cells (kernels/td.cu `TIGHT`, MATH.md Measurement 63): boards with a 16384 and at most K
# empty cells get their own table. The third table starts as a copy of the second, so the network is the same function
# at the start. Stage 1 and the open late table are frozen (base rate 1e-12); G2048_ALPHA2 is the rate of the tight table.
# 90% of games restart from pooled boards at the first 16384.
# Usage: tight.sh NAME START2 K RATE_PER_WEIGHT SECONDS SNAPS [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; K=$3; RATE=$4; SECS=$5; SNAPS=$6; shift 6
if [ ! -f weights/$NAME.bin ]; then
python3 - $START weights/$NAME.bin <<'PY'
import sys, numpy as np
w = np.fromfile(sys.argv[1], dtype=np.float32); h = w.size // 2
np.concatenate([w, w[h:]]).tofile(sys.argv[2])
PY
fi
env "$@" G2048_NET=8x6 G2048_STAGES=3 G2048_TIGHT=$K G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 0.000000000001 >> runs/$NAME.log 2>&1
