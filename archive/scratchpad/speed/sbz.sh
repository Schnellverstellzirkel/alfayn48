#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp4; export RAYON_NUM_THREADS=1
VB="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ahead 6 --pcut 1e-2"
V5="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead 4 --no4 2"
one() { n=$1; b=$2; shift 2; perf stat -e task-clock,L1-dcache-load-misses,cache-misses -x, -o $T/sby.perf $b "$@" 2> /dev/null > $T/sby.out; echo "$n: $(awk -F, '/task-clock/{printf "%.2f CPU s", $1 / 1000} /L1-dcache|cache-misses/{printf " | %s %.3e", $3, $1}' $T/sby.perf) | $(md5sum < $T/sby.out | cut -c1-8)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/sbz.log; }



one "big table, 8-byte entries, 2^17" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v16s17 1 9 $VB; one "five shapes exact 4 tiles, 8-byte entries, 2^17" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v16s17 2 9 $V5; one "big table, 8-byte entries, 2^16" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v16 1 9 $VB; one "big table, 8-byte entries, 2^17" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v16s17 1 9 $VB
