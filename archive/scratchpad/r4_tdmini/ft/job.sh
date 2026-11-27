#!/bin/bash
# usage: job.sh NAME GAMES ARGS...   one fine-tune (or control) run on the 75/25 starts, log in ft/NAME.log
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
n=$1; g=$2; shift; shift
taskset -c 12,13 $O/tdmini_v4 train --start mix75 --games $g --seed 4242 --evals 0.1,0.3,1,3,10 --evals2 0.01,0.02,0.05,0.2,0.5,0.7,1.5,2,5,7 "$@" > $O/ft/$n.log 2>&1
