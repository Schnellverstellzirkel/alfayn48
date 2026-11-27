#!/bin/bash
# data agent 2026-11-24 option 3, stage 1: the two small solves (A prime 1.8e9 states, B 5.1e9), each peak measured by /usr/bin/time
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=1; P=/mnt/steamlibrary/g2048math/pools/our32512.bin
run() { echo "== $1 scap $2 $3"; /usr/bin/time -f "%e s %M KB" target/release/blku 8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/$1.bin --smin 32512 --min 1 --dup 10 --scap $2 $3 --probe $P /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/probe_$1_$2.txt 2>&1 | grep -v "^   family\|tile sum .*% of the states"; }
run listAp_home 32790; run listB_obs200 32848
