#!/bin/bash
# short runs (each under 1 minute) on the test CPUs, after the previous chain
until grep -q CHAINDONE /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g7_td.txt 2>/dev/null; do sleep 3; done
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/inforelax_v5
r() { o=$1; shift; timeout 110 taskset -c 12,13 $B "$@" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/$o.txt 2>&1; }
r g6_cell 2 6 2 --seqs 500 --tasks zero --coupling cell
r g6_cell 2 6 2 --seqs 500 --tasks noise --sig 0.01,0.03 --coupling cell
r g8_exact 2 8 0 --seqs 16 --tasks exact
r g8_noise 2 8 0 --seqs 16 --tasks noise --sig 0.01
r g8_noise 2 8 0 --seqs 16 --tasks noise --sig 0.003
r g8_prune 2 8 0 --seqs 16 --tasks prune --sig 0.001
r g8_prune 2 8 0 --seqs 16 --tasks prune --sig 0.003
r g8_noise 2 8 0 --seqs 16 --tasks noise --sig 0.03
r g8_width 2 8 0 --seqs 6 --tasks width
echo CHAINDONE >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g8_width.txt
