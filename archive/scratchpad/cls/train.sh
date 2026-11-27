#!/bin/bash
# cls1 (networks agent 2026-11-23, coordinator after Lean 9.79/9.80): on-policy fine-tune of f94's tables 4 to 10 (mask 2032) with
# restarts from plugpool.bin: 11,562 boards at tile sums 28672 to 31232 from the 1,927 of 6,000 rung-4 games (r4_s300*, s30003
# held out) that later form a row-1 plug from 31744 (Lean 9.79: +11.5 +- 1.8 value error, 1.2 points of P; Lean 9.80: the plug is the
# price of a squeeze that starts more than three moves earlier). The rest of the pool rotates crossing boards (POOLCROSS).
# Rate 1.5625e-4 (x11/x12), EMA window 40 x 120 s, 7,200 s of training, then gates on the EMA net. Current trainer (tgt_net, 11-20).
cd /home/amipo/workspace/Glass-of-water/g2048
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/cls
[ -f weights/cls1.bin ] || cp /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin weights/cls1.bin
env G2048_NET=8x6 G2048_STAGES=11 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 \
  G2048_A2MASK=2032 G2048_ALPHA2=0.00015625 G2048_RESTART=1 G2048_POOLFILE=$D/plugpool.bin G2048_POOLCROSS=1 G2048_ENDWIN=1 G2048_LATEONLY=1 \
  G2048_EMA=$D/cls1_ema.bin G2048_EMA_FIRST=2 G2048_EMA_EVERY=120 G2048_EMA_WINDOW=40 G2048_EMA_SAVE=1800 G2048_SAVE_EVERY=1800 \
  /mnt/steamlibrary/g2048math/tgt_net/release/train_gpu cls1 7200 65536 0.000000000001 1 >> $D/train.log 2>&1
echo "trainer ended $(date +%H:%M), exit $?"; tail -3 $D/train.log | cut -c1-200
