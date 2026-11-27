#!/bin/bash
# short runs (each under 1 minute) on the test CPUs, after the previous chain
until grep -q CHAINDONE /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g8_width.txt 2>/dev/null; do sleep 3; done
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/inforelax_v6
r() { o=$1; shift; timeout 110 taskset -c 12,13 $B "$@" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/$o.txt 2>&1; }
r g6_subgoal 2 6 2 --seqs 500 --tasks subgoal
r g6_prune0 2 6 2 --seqs 500 --tasks exact,prune --sig 0.0003
r g5_noise 2 5 2 --seqs 500 --tasks noise,prune --sig 0.001,0.003,0.01,0.03
r g7_subgoal 2 7 1 --seqs 100 --tasks subgoal
r g7_noise 2 7 1 --seqs 100 --tasks noise --sig 0.001
r g7_td 2 7 1 --seqs 60 --tasks td --tdgames 0.5 --tdkind nt
echo CHAINDONE >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g7_subgoal.txt
