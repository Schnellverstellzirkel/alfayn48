#!/bin/bash
# TC fine-tuning of the late network in 64-bit (MATH.md Lemmas 17, 18): starts from the 2 h snapshot of s2w64,
# stage 1 frozen, TC base rate 0.1 total (1.5625e-3 per weight) on stage 2, 90% restarts from 16384 boards.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
until [ -f weights/s2w64_t7200.bin ] && [ $(( $(date +%s) - $(stat -c %Y weights/s2w64_t7200.bin) )) -gt 20 ]; do sleep 30; done
cp weights/s2w64_t7200.bin weights/s2tc64.bin
G2048_NET=8x6 G2048_W64=1 G2048_TC=1 G2048_STAGES=2 G2048_ALPHA2=0.0015625 G2048_RESTART=0.9 G2048_SNAP=1800,3600,7200,14400 \
  flock -s $L target/release/train_gpu s2tc64 1000000 65536 0.000000000001 > runs/s2tc64.log 2>&1
