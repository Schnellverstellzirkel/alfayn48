#!/bin/bash
# cost rows for the table with 5-cell shapes in the last stage
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v15; L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/cost5.log; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp4
one() { name=$1; g=$2; shift 2; perf stat -e task-clock -x, -o $T/cost.perf $R $g 9 "$@" > $T/cost.out 2> $T/cost.err
  cpu=$(awk -F, '/task-clock/{printf "%.1f", $1 / 1000}' $T/cost.perf); mv=$(grep -a -o 'mean length [0-9]*' $T/cost.out | grep -o '[0-9]*')
  echo "$name | $g games | $(echo "$cpu $g" | awk '{printf "%.1f", $1 / $2}') CPU s per game | $mv moves per game | $(echo "$cpu $g $mv" | awk '{printf "%.2f", 1000 * $1 / ($2 * $3)}') ms per move | $(grep -a 'reach 16384' $T/cost.out | tr -s ' ')" >> $L; }
VB="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt"
one "five shapes + L5, P5 in the last stage, --ahead 6 --pcut 1e-2" 2 $VB --ahead 6 --pcut 1e-2
one "five shapes + L5, P5 in the last stage, exact --ahead 3 --no4 2" 2 $VB --ahead 3 --no4 2
one "five shapes + L5, P5 in the last stage, --ahead 6 --pcut 1e-2 --lhand 13" 2 $VB --ahead 6 --pcut 1e-2 --lhand 13
one "five shapes + L5, P5 in the last stage, exact --ahead 4 --no4 2" 2 $VB --ahead 4 --no4 2
