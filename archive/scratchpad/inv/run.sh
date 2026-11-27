#!/bin/bash
# data agent inventory run: whole player at 3-ply on the CPU (rule dropped), 100 games from the 16384 pool, 1 core
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/inv
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math

grep -E "^(Cached|MemFree|MemAvailable)" /proc/meminfo > $S/mem_before.txt
export PLAYER_DROP=rule
/usr/bin/time -v -o $S/time.txt perf record -F 499 -o $S/perf.data -- bash runs/player.sh 100 777 $S/p100.out $M/pools/leaf_f94_16384.bin > $S/player.txt 2>&1
grep -E "^(Cached|MemFree|MemAvailable)" /proc/meminfo > $S/mem_after.txt
