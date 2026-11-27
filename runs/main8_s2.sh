#!/bin/bash
# 2026-11-08: main8 flat at 19.2-20.5% (32768, greedy) for 3 h at 1.5625e-4 after the e75M restart.
# Next: 2 stage networks split at the first 16384 (Yeh et al. 2016; Guei et al. 3-stage reaches 72.8% at 5-ply).
# Both stages start from the current main8 weights. Same rate, no restarts.
cd /home/amipo/workspace/Glass-of-water/g2048
W=weights/main8.bin; L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
m0=$(stat -c %Y $W)
while [ "$(stat -c %Y $W)" = "$m0" ]; do sleep 5; done
sleep 20
kill 1347383; while kill -0 1347383 2>/dev/null; do sleep 1; done
cp $W weights/main8_p75x.bin
echo "switch at $(date +%H:%M:%S)"
G2048_NET=8x6 G2048_STAGES=2 G2048_MAXGAMES=50000000 flock -s $L target/release/train_gpu main8 1000000 65536 0.00015625 > runs/main8_s2.log 2>&1
