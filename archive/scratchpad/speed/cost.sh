#!/bin/bash
# cost of the exact look-ahead and of --pcut: CPU s per game and per move, counts per move
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_pcut4; L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/cost2.log
one() { name=$1; g=$2; shift 2; perf stat -e task-clock -x, -o /tmp/claude-1000/cost.perf $R $g 9 "$@" > /tmp/claude-1000/cost.out 2> /tmp/claude-1000/cost.err
  cpu=$(awk -F, '/task-clock/{printf "%.1f", $1 / 1000}' /tmp/claude-1000/cost.perf); mv=$(grep -a -o 'mean length [0-9]*' /tmp/claude-1000/cost.out | grep -o '[0-9]*')
  echo "$name | $g games | $(echo "$cpu $g" | awk '{printf "%.1f", $1 / $2}') CPU s per game | $mv moves per game | $(echo "$cpu $g $mv" | awk '{printf "%.2f", 1000 * $1 / ($2 * $3)}') ms per move | $(grep -a pcut /tmp/claude-1000/cost.err | cut -c8-140)" >> $L; }
V30="--v 30"; V5="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13"
one "v30 exact --ahead 4 --no4 2" 2 $V30 --ahead 4 --no4 2
for P in 1e-2 1e-3 1e-4; do one "v30 --ahead 5 --pcut $P" 2 $V30 --ahead 5 --pcut $P; done
for P in 1e-2 1e-3; do one "v30 --ahead 6 --pcut $P" 2 $V30 --ahead 6 --pcut $P; done
one "five shapes exact --ahead 4 --no4 2" 2 $V5 --ahead 4 --no4 2
for P in 1e-2 1e-3 1e-4; do one "five shapes --ahead 5 --pcut $P" 2 $V5 --ahead 5 --pcut $P; done
for P in 1e-2 1e-3; do one "five shapes --ahead 6 --pcut $P" 2 $V5 --ahead 6 --pcut $P; done
one "v30 exact --ahead 5 --no4 2" 2 $V30 --ahead 5 --no4 2
one "v30 --ahead 6 --pcut 1e-4" 2 $V30 --ahead 6 --pcut 1e-4
one "five shapes --ahead 6 --pcut 1e-4" 2 $V5 --ahead 6 --pcut 1e-4
one "five shapes exact --ahead 5 --no4 2" 2 $V5 --ahead 5 --no4 2
