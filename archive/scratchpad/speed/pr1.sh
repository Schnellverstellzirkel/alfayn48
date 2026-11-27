#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp4
VB="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt"
RAYON_NUM_THREADS=1 perf record -q -o $T/pr.data /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v15 1 9 $VB --ahead 6 --pcut 1e-2 > $T/pr.out 2> $T/pr.err
perf report -i $T/pr.data --stdio 2>/dev/null | grep -v "^#" | grep -v "^$" | head -12 | cut -c1-150 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pr1.log
grep -a "pcut |" $T/pr.err | cut -c1-200 >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pr1.log; grep -a "mean length\|reach 16384" $T/pr.out | tr -s ' ' | tr '\n' ' ' >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pr1.log
