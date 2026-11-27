#!/bin/bash
# gprof.sh UNTIL_EPOCH (architecture agent, 2026-11-23, coordinator: the card side is the limit at 96%). One --gshared client of the live player,
# 200 games from 28672 (seed 41), with G2048_GPUPROF=1 (the server's step times by CUDA events: collect, upload, zero, insert, sort, value,
# combine, download, send; nodes, hash slots and distinct leaves per request), then the same under nsys (CUDA trace: time per kernel).
# Run alone on the card, so the event times are not inflated by another context's time slices.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf
G2048_GPUPROF=1 bash runs/player.sh 200 41 $N/gp_prof.out $M/pools/entry_28672.bin > /dev/null 2>&1; grep -h "gpuflight" $N/gp_prof.out.log | cut -c1-900
DEBUGINFOD_URLS= nsys profile -t cuda -o $N/gp_nsys --force-overwrite true -e PLAYER_CONF=$PLAYER_CONF bash runs/player.sh 100 42 $N/gp_nsys.out $M/pools/entry_28672.bin > $N/gp_nsys.txt 2>&1
nsys stats -r cuda_gpu_kern_sum --format csv $N/gp_nsys.nsys-rep 2>/dev/null | head -25 | cut -c1-200
