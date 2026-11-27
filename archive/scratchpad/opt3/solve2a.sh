#!/bin/bash
# data agent 2026-11-24 option 3: A prime at uni8q's scap 32848 (measured 0.58 GB peak at 32790, 1.8e9 states)
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=1; P=/mnt/steamlibrary/g2048math/pools/our32512.bin
echo "== listAp_home scap 32848"; /usr/bin/time -f "%e s %M KB" target/release/blku 8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/listAp_home.bin --smin 32512 --min 1 --dup 10 --scap 32848 --probe $P /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/probe_listAp_home_32848.txt 2>&1 | grep -v "^   family\|tile sum .*% of the states"
