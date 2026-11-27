#!/bin/bash
# 2026-11-08 15:45: 2-stage main8 after 5.7 h. Paired vs the 1-stage 09:44 check on the same 2000 games:
# 32768 +1.9 points (z 1.5, not significant), 16384 -4.5 points (z -3.6, significant).
# The early-phase network got worse while the late one improved. Keep the late network, put back the
# 1-stage early network (main8_p75x), and freeze it: alpha 1e-12 for stage 1, G2048_ALPHA2 = 1.5625e-4 for stage 2.
cd /home/amipo/workspace/Glass-of-water/g2048
W=weights/main8.bin; L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
m0=$(stat -c %Y $W)
while [ "$(stat -c %Y $W)" = "$m0" ]; do sleep 5; done
sleep 30
kill 1475128; while kill -0 1475128 2>/dev/null; do sleep 1; done
cp $W weights/main8_s2a.bin
python3 -c "
import numpy as np
s=np.fromfile('weights/main8_s2a.bin',dtype=np.float32); p=np.fromfile('weights/main8_p75x.bin',dtype=np.float32)
assert len(s)==2*len(p); s[:len(p)]=p; s.tofile('weights/main8.bin')"
echo "switch at $(date +%H:%M:%S)"
G2048_NET=8x6 G2048_STAGES=2 G2048_ALPHA2=0.00015625 G2048_MAXGAMES=50000000 flock -s $L target/release/train_gpu main8 1000000 65536 0.000000000001 > runs/main8_s2f.log 2>&1
