#!/bin/bash
# perfcl.sh UNTIL (architecture agent, 2026-11-23, idea 1): where a card client's CPU time goes. One --gshared client of the live player,
# 600 games from 28672 (seed 41), under perf record (user space, 499 Hz). Then the top symbols, and the share of the flight's tree walk
# (ensure, fchance, fbest, T1/T2, mv4, spawned) against the rest (tables, frames, envelope, luck columns, net on the CPU).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
export DEBUGINFOD_URLS=; cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf
perf record -F 499 -e cpu-clock:u -o $N/perfcl.data -- bash runs/player.sh 600 41 $N/pc.out $M/pools/entry_28672.bin > $N/perfcl.txt 2>&1
grep -h "gpuflight\|s per game per core" $N/pc.log | cut -c1-300
perf report -i $N/perfcl.data --no-children --sort symbol --stdio 2>/dev/null | grep -v "^#" | grep -v "^$" | head -40 | cut -c1-150
