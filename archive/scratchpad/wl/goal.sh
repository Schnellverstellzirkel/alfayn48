#!/bin/bash
# data agent 2026-11-23: stage-goal solves (coordinator's (a) next cascade tile, (b) small-sum cap), cap 60M states (1.5 GB at 24 bytes), exact value and root move values
cd /home/amipo/workspace/Glass-of-water/g2048; export GOAL_VALUE=1
R=target/release/repr_solve; M=/mnt/steamlibrary/g2048math/pools
# Lean's turning boards (losing rung-4 games, 20480 to 31744): goal = the next cascade merge (auto), caps +32, +64, +128; 30 boards, every 47th
T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/turn/turning_boards.bin
for k in 32 64 128; do echo "== turning goal auto cap +$k"; GOAL_STEP=47 stdbuf -oL /usr/bin/time -f "%e s %M KB" $R goal $T 30 60000000 0 +$k | stdbuf -oL cut -c1-300; done
# near-win boards: the goal is the 2048 (the win), the cap is the small sum plus K
for f in btb_sum32700 btb_sum32740 btb_over32766; do for k in 64 128; do echo "== $f goal 2048 cap +$k"; stdbuf -oL /usr/bin/time -f "%e s %M KB" $R goal $M/$f.bin 10 60000000 11 +$k | stdbuf -oL cut -c1-300; done; done
