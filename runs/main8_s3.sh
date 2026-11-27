#!/bin/bash
# 2026-11-08 19:00: 2-stage main8 with frozen early stage flat for 3 h (23.15 -> 21.9, 21.4, 22.5%; paired z -0.5).
# Next: 3 stages (TDL2048): none / 16384 / 16384 + 8192. Stages 0 and 1 frozen, stage 2 starts as a copy of stage 1 and trains.
cd /home/amipo/workspace/Glass-of-water/g2048
W=weights/main8.bin; L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
m0=$(stat -c %Y $W)
while [ "$(stat -c %Y $W)" = "$m0" ]; do sleep 5; done
sleep 30
kill 1735683; while kill -0 1735683 2>/dev/null; do sleep 1; done
cp $W weights/main8_s2f.bin
python3 -c "
import numpy as np
s=np.fromfile('weights/main8_s2f.bin',dtype=np.float32); h=len(s)//2
np.concatenate([s, s[h:]]).tofile('weights/main8.bin')"
echo "switch at $(date +%H:%M:%S)"
G2048_NET=8x6 G2048_STAGES=3 G2048_ALPHA2=0.00015625 G2048_MAXGAMES=50000000 flock -s $L target/release/train_gpu main8 1000000 65536 0.000000000001 > runs/main8_s3.log 2>&1
