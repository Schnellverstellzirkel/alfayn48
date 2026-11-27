#!/bin/bash
# cols.sh TRACE PREFIX MODE=WEIGHTS ...: one luck column and one per-move dump per mode, the GPU loaded once per mode
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
T=$1; P=$2; shift 2
for mw in "$@"; do m=${mw%%=*}; w=${mw#*=}; flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol $T $w 8x6 $m ${P}_$m.col --dump ${P}_$m.dump 2>&1 | grep "^luckcol\|panick\|error"; done
