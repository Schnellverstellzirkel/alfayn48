#!/bin/bash
# short runs (each under 1 minute) on the test CPUs
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/inforelax_v2
r() { o=$1; shift; timeout 100 taskset -c 12,13 $B "$@" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/$o.txt 2>&1; }
r g7_time 2 7 1 --seqs 16 --tasks width,exact
r g6_noise2 2 6 2 --seqs 500 --tasks noise --sig 0.001,0.003
r g6_prune 2 6 2 --seqs 500 --tasks prune --sig 0.001,0.003,0.01
r g6_prune 2 6 2 --seqs 500 --tasks prune --sig 0.03,0.1
r g6_td 2 6 2 --seqs 250 --tasks td,tdpol --tdgames 1
r g6_band 2 6 2 --seqs 500 --tasks band --sig 0.01 --bands 0,0.01,0.02,0.05
r g6_band 2 6 2 --seqs 500 --tasks band --sig 0.03 --bands 0,0.03,0.06,0.15
echo CHAINDONE >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g6_band.txt
