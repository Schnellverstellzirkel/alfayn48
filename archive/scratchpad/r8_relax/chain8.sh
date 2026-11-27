#!/bin/bash
# short runs (each under 1 minute) on the test CPUs, after the previous chain
until grep -q CHAINDONE /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g6_band.txt 2>/dev/null; do sleep 3; done
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/inforelax_v4
r() { o=$1; shift; timeout 110 taskset -c 12,13 $B "$@" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/$o.txt 2>&1; }
r g6_backup 2 6 2 --seqs 500 --tasks backup --sig 0.03
r g7_noise 2 7 1 --seqs 100 --tasks noise --sig 0.01
r g7_noise 2 7 1 --seqs 100 --tasks noise --sig 0.03
r g7_zero 2 7 1 --seqs 100 --tasks zero
r g7_prune 2 7 1 --seqs 100 --tasks prune --sig 0.001,0.003
r g7_noise 2 7 1 --seqs 100 --tasks noise --sig 0.003
r g7_prune 2 7 1 --seqs 100 --tasks prune --sig 0.01
r g7_round 2 7 1 --seqs 100 --tasks round --rsteps 0.05
r g7_noise 2 7 1 --seqs 100 --tasks noise --sig 0.1
r g7_pol 2 7 1 --seqs 100 --tasks pol --psig 0.1
r g7_td 2 7 1 --seqs 60 --tasks td --tdgames 0.5
echo CHAINDONE >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g7_td.txt
