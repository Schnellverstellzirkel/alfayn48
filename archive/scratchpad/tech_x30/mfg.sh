#!/bin/bash
export RAYON_NUM_THREADS=4
/usr/bin/time -f "%e s, %M KB" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mft/target/release/mfg 3 7 0 --breaks 1 --games 20000 2>&1
