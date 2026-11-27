#!/bin/bash
# 2026-11-09: float32 rounding test. Same as the regressed final stage (main8_e75M at per-weight rate 1.5625e-5,
# 25M games, 65536 parallel games) but with double-precision weights (G2048_W64). The float32 run fell from
# 19.65% to 14.0% (1-ply, 2000 games) and its training-time 32768 rate from 18.9% to 13.5%.
cd /home/amipo/workspace/Glass-of-water/g2048
G2048_NET=8x6 G2048_W64=1 G2048_MAXGAMES=25000000 G2048_SNAP=3600,7200,10800 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock target/release/train_gpu w64e75 1000000 65536 0.000015625 > runs/w64e75.log 2>&1
