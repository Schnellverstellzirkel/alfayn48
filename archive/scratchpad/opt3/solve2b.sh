#!/bin/bash
# data agent 2026-11-24 option 3: uni8q's own list from 32512 (5.66e10 states, u16), probed on our32512.
# Memory from measurement: peak = 2.1x (B) to 2.8x (A prime) the summed largest layers; A sums 5.59 GB at 32 bits = 2.8 GB at 16, so about 7.8 GB.
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=2; P=/mnt/steamlibrary/g2048math/pools/our32512.bin
echo "== listA_uni8q scap 32848 u16"; /usr/bin/time -f "%e s %M KB" target/release/blku 8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --probe /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/probeA_pool.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/probe_listA_uni8q_32848.txt 2>&1 | grep -v "^   family\|tile sum .*% of the states"
