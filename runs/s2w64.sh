#!/bin/bash
# 2026-11-09: 64-bit fine-tune of the late network (stage 2) of the combo. Lemma 10: max tile never shrinks, so
# stage 2's TD targets never read stage 1, and the late network can be trained alone and combined afterwards.
# Stage 1 frozen (1e-12), stage 2 at the final TDL rate 1.5625e-5 per weight, 90% of new games start from a pooled
# 16384 board. Starts after the double-learning test (runs/dblft.sh) has finished training.
cd /home/amipo/workspace/Glass-of-water/g2048; L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
until [ -s eval/dblft.out ] || [ -f eval/w64_dblft.txt ]; do sleep 60; done
cp eval/main8_combo.bin weights/s2w64.bin
G2048_NET=8x6 G2048_W64=1 G2048_STAGES=2 G2048_ALPHA2=0.000015625 G2048_RESTART=0.9 G2048_SNAP=3600,7200,14400 \
  flock -s $L target/release/train_gpu s2w64 1000000 65536 0.000000000001 > runs/s2w64.log 2>&1
