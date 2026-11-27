#!/bin/bash
# Third stage (Guei et al. 2022: boards with a 16384 and an 8192 get their own table). Stages 1 and 2 are frozen
# (the base rate is 1e-12 and G2048_ALPHA2 is the rate of the last stage). 90% of games restart from pooled boards
# taken when a 16384 and an 8192 are first on the board (G2048_POOLSTAGE).
# Usage: s3.sh NAME START2 INIT RATE_PER_WEIGHT SECONDS SNAPS [VAR=VALUE ...]
#   START2 = a 2-stage file, kept as stages 1 and 2. INIT = copy (the third stage starts as a copy of the second)
#   or a number (every weight of the third stage starts there; 5000 = the optimistic start of the published recipe).
#   Weights are f32 unless G2048_W64=1 is passed. The file weights/NAME.bin holds 3 stages (1.6 GB).
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; START=$2; INIT=$3; RATE=$4; SECS=$5; SNAPS=$6; shift 6
if [ ! -f weights/$NAME.bin ]; then
python3 - $START $INIT weights/$NAME.bin <<'PY'
import sys, numpy as np
w = np.fromfile(sys.argv[1], dtype=np.float32); h = w.size // 2
t = w[h:] if sys.argv[2] == 'copy' else np.full(h, float(sys.argv[2]), dtype=np.float32)
np.concatenate([w, t]).tofile(sys.argv[3])
PY
fi
env "$@" G2048_NET=8x6 G2048_STAGES=3 G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_POOLSTAGE=1 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 0.000000000001 >> runs/$NAME.log 2>&1
