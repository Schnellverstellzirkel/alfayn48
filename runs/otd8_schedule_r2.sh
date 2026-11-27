#!/bin/bash
# Restart after the 2026-11-06 21:37 suspend hang: resumes from the 21:30 save (9,577,502 games into the 27.9M stage).
# TDL2048's OTD schedule for main8 (8x6, V_init 320k): total-feature rate 0.1 until 50M episodes, 0.01 until 75M, 0.001 until 100M.
# main8 already has 19.3M episodes at 0.1. Rates per weight = total / 64 features.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
G2048_NET=8x6 G2048_MAXGAMES=18322498 flock -s $L target/release/train_gpu main8 1000000 65536 0.0015625 > runs/main8_p50c.log 2>&1
cp weights/main8.bin weights/main8_e50M.bin
G2048_NET=8x6 G2048_MAXGAMES=25000000 flock -s $L target/release/train_gpu main8 1000000 65536 0.00015625 > runs/main8_p75.log 2>&1
cp weights/main8.bin weights/main8_e75M.bin
G2048_NET=8x6 G2048_MAXGAMES=25000000 flock -s $L target/release/train_gpu main8 1000000 65536 0.000015625 > runs/main8_p100.log 2>&1
cp weights/main8.bin weights/main8_e100M.bin
