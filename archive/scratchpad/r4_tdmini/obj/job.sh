#!/bin/bash
# usage: job.sh NAME GAMES EVALS ARGS...   one training with 7 patterns from random starts, log in obj/NAME.log
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
n=$1; g=$2; e=$3; shift; shift; shift
taskset -c 12,13 $O/tdmini_v5 train --start random --games $g --big --evals $e --ply2 20000 "$@" > $O/obj/$n.log 2>&1
