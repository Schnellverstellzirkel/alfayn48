#!/bin/bash
# usage: job3.sh NAME ARGS...   retrains one player (same seed, same result as the first run), saves its weights
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
n=$1; shift
taskset -c 12,13 $O/tdmini_v2 train "$@" --evals 1000 --save $O/$n.net > $O/r2_$n.log 2>&1
