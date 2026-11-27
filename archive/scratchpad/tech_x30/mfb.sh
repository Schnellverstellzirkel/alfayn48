#!/bin/bash
export RAYON_NUM_THREADS=4
for W in 1 0; do echo "=== W $W, one broken link allowed"; /usr/bin/time -f "%e s, %M KB" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mft/target/release/mfb 3 7 $W --breaks 1 2>&1; done
