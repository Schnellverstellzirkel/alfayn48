#!/bin/bash
# more rows of the cost table: P = 3e-3 and the lines-and-squares player
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_pcut4; L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/cost4.log; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp4
one() { name=$1; g=$2; shift 2; perf stat -e task-clock -x, -o $T/cost.perf $R $g 9 "$@" > $T/cost.out 2> $T/cost.err
  cpu=$(awk -F, '/task-clock/{printf "%.1f", $1 / 1000}' $T/cost.perf); mv=$(grep -a -o 'mean length [0-9]*' $T/cost.out | grep -o '[0-9]*')
  echo "$name | $g games | $(echo "$cpu $g" | awk '{printf "%.1f", $1 / $2}') CPU s per game | $mv moves per game | $(echo "$cpu $g $mv" | awk '{printf "%.2f", 1000 * $1 / ($2 * $3)}') ms per move | $(grep -a pcut $T/cost.err | cut -c8-140)" >> $L; }
V30="--v 30"; V5="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13"; V2="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/real1x4.ltab --lstages 11,12,13"
one "lines and squares exact --ahead 4 --no4 2" 2 $V2 --ahead 4 --no4 2
one "lines and squares --ahead 5 --pcut 1e-2" 2 $V2 --ahead 5 --pcut 1e-2
one "lines and squares --ahead 6 --pcut 1e-2" 2 $V2 --ahead 6 --pcut 1e-2
one "five shapes --ahead 5 --pcut 3e-3" 2 $V5 --ahead 5 --pcut 3e-3
one "five shapes --ahead 6 --pcut 3e-3" 2 $V5 --ahead 6 --pcut 3e-3
one "v30 --ahead 6 --pcut 3e-3" 2 $V30 --ahead 6 --pcut 3e-3
one "lines and squares --ahead 6 --pcut 3e-3" 2 $V2 --ahead 6 --pcut 3e-3
one "lines and squares --ahead 5 --pcut 1e-3" 2 $V2 --ahead 5 --pcut 1e-3
one "lines and squares exact --ahead 5 --no4 2" 2 $V2 --ahead 5 --no4 2
