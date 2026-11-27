#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
for v in v3t v2a v2b v4a; do date; $S/meas.sh $T/$v/release $v w2; done
date; echo "### q4 done"
