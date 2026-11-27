#!/bin/bash
# paired in time: the tables of the pruned searches as a default (luck_pt), as environment variables for every class, and the tables of before
D="--plyempty 0:5,1:5,2:5 --cprob 0.2 --fold"
for r in 1 2; do
  LUCK=target_speed/release/luck /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh p${r}_default 32 3 $D
  LUCK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_pt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh p${r}_pt 32 3 $D
  LUCK=target_speed/release/luck G2048_TTBITS=14 G2048_LCBITS=16 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh p${r}_env 32 3 $D
done
