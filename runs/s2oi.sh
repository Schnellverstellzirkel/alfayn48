#!/bin/bash
# Late network from a fresh optimistic start (Guei et al. 2022, section IV-C2: the second stage gets its own optimistic
# training from 16384 boards; MATH.md Lemma 20). Stage 1 = w64e75_t10800, frozen. Stage 2 = 5000 per weight (V_init 320k).
# 64-bit, 90% of games restart from pooled 16384 boards. Usage: s2oi.sh PHASE RATE_PER_WEIGHT [tc]
#   phase 1: 0.0015625 (total 0.1)   phase 2: 0.00015625   phase 3: 0.000015625   phase 4: 0.0015625 tc
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
PH=$1; RATE=$2; TC=$3
if [ "$PH" = 1 ] && [ ! -f weights/s2oi.bin ]; then
python3 - <<'PY'
import numpy as np
e=np.fromfile('weights/w64e75_t10800.bin',dtype=np.float32)
np.concatenate([e,np.full(e.size,5000.0,dtype=np.float32)]).tofile('weights/s2oi.bin')
PY
fi
[ "$TC" = tc ] && export G2048_TC=1
G2048_NET=8x6 G2048_W64=1 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_SNAP=3600,7200,14400,21600,28800,43200,57600 \
  flock -s $L target/release/train_gpu s2oi 1000000 65536 0.000000000001 >> runs/s2oi_p$PH.log 2>&1
