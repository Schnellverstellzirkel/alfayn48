#!/bin/bash
# data agent 2026-11-25: same-bytes check of the s+4 free in blku and repr_probeu on A prime (scap 32790), against blku's old probe file; peak memory old against new
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; P=/mnt/steamlibrary/g2048math/pools/our32512.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=3
for b in target/release/blku target/release/repr_probeu $S/blku_before_free; do n=$(basename $b)
  /usr/bin/time -f "$n: %e s %M KB" $b 8 $S/listAp_home.bin --smin 32512 --min 1 --dup 10 --scap 32790 --probe $P $S/freechk_$n.txt 2>&1 | grep -E "KB$"
  if cmp -s $S/freechk_$n.txt $S/probe_listAp_home_32790.txt; then echo "$n: probe identical to blku's old probe"; else echo "$n: probe DIFFERS"; fi; done
