#!/bin/bash
# partA.sh R: levels 5, 4 and 3 in a row
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq
for L in 5 4 3; do bash $S/grow/solve_levels3.sh $1 $L; done
