#!/bin/bash
# gprof.sh UNTIL_EPOCH (architecture agent, 2026-11-23, coordinator: the card side is the limit at 96%). One --gshared client of the live player,
# 200 games from 28672 (seed 41), with G2048_GPUPROF=1 (the server's step times by CUDA events: collect, upload, zero, insert, sort, value,
# combine, download, send; nodes, hash slots and distinct leaves per request), then the same under nsys (CUDA trace: time per kernel).
# gprof_alone.sh: the same, queued with --gpu 2100 so no other shared client fits beside it (the card has about 2,418 MiB free with the server alone). It logs the card processes before and after.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
export DEBUGINFOD_URLS=; cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf
echo "card apps at start: $(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader | tr "\n" " ")"
G2048_GPUPROF=2 bash runs/player.sh 200 41 $N/gpa_prof.out $M/pools/entry_28672.bin > /dev/null 2>&1; grep -h "gpuflight" $N/gpa_prof.log | cut -c1-900
DEBUGINFOD_URLS= nsys profile -t cuda -o $N/gpa_nsys --force-overwrite true -e PLAYER_CONF=$PLAYER_CONF bash runs/player.sh 100 42 $N/gpa_nsys.out $M/pools/entry_28672.bin > $N/gpa_nsys.txt 2>&1
for r in cuda_gpu_kern_sum cuda_gpu_mem_time_sum cuda_api_sum; do nsys stats -r $r --format csv $N/gpa_nsys.nsys-rep 2>/dev/null | head -25 | cut -c1-200; done
echo "card apps at end: $(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader | tr "\n" " ")"
bash $N/graphchk.sh
