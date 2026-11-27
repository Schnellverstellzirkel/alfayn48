#!/bin/bash
# how the trainer spends its time: 1 thread, 1-ply and --ahead2, with squares and stages
T=/home/amipo/workspace/Glass-of-water/g2048/target/release/tdlines; O=/tmp/claude-1000/td_speed.bin
for A in "" "--ahead2"; do n=20000; [ -n "$A" ] && n=1000
  RAYON_NUM_THREADS=1 perf stat -e instructions,cycles,L1-dcache-load-misses,task-clock -x, -o /tmp/claude-1000/td.perf $T $O $n 5 --squares --stages 11,12,13 $A > /tmp/claude-1000/td.out 2>&1
  printf "tdlines %s %d games: " "${A:-1-ply}" $n; awk -F, '/instr|cycles|L1|task/{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/td.perf; grep -o "last [0-9]*: mean score [0-9]*, moves [0-9]*" /tmp/claude-1000/td.out | tail -1; done
