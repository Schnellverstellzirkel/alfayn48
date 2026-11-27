#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ ! -e $S/gpu_gap ]; do sleep 10; done
until [ -e $S/tfl_r1_5_a.out ] || [ -e $S/tfl_r1_5_a.log ]; do sleep 10; done   # the run has started
touch $S/gpu_gap
until grep -q 'r1 seed 5' $S/tfl_r1_5.log 2>/dev/null; do sleep 10; done
bash $S/gap.sh
