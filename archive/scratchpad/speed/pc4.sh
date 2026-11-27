#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; T=$(mktemp -d -p /tmp/claude-1000)
A="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead 4 --pcut 1e-2"
for B in rails_pcut3 rails_pcut4; do perf stat -e task-clock,instructions -x, -o $T/p /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/$B 1 9 $A > $T/$B.out 2> $T/$B.err; echo "$B: $(awk -F, '{printf "%s %.3e | ", $3, $1}' $T/p) $(grep -a -o 'mean length [0-9]*' $T/$B.out)"; done
cmp -s $T/rails_pcut3.out $T/rails_pcut4.out && echo "same bytes: the score of the shapes through the band table"; grep -a pcut $T/rails_pcut4.err | cut -c1-170
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/shapecheck_p4 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab lines,squares,L,T,S --stages 11,12,13 --boards 100000 | tail -1; rm -rf $T
