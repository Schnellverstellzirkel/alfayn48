#!/bin/bash
# data agent 2026-11-23: stage-goal solves, second pass with the fixed goal (no code 1 or 2 goals) and the in-expansion state cap
cd /home/amipo/workspace/Glass-of-water/g2048; export GOAL_VALUE=1
R=target/release/repr_solve; M=/mnt/steamlibrary/g2048math/pools; W=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wl
T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/turn/turning_boards.bin
echo "== turning goal auto cap +32 (root moves in the real frame)"; GOAL_STEP=47 stdbuf -oL /usr/bin/time -f "%e s %M KB" $R goal $T 30 60000000 0 +32 | stdbuf -oL cut -c1-300
for k in 64 128; do echo "== turning goal auto cap +$k"; GOAL_STEP=47 stdbuf -oL /usr/bin/time -f "%e s %M KB" $R goal $T 30 60000000 0 +$k | stdbuf -oL cut -c1-300; done
for f in btb_sum32700 btb_sum32740 btb_over32766; do for k in 64 128; do echo "== $f goal 2048 cap +$k"; stdbuf -oL /usr/bin/time -f "%e s %M KB" $R goal $M/$f.bin 10 60000000 11 +$k | stdbuf -oL cut -c1-300; done; done
