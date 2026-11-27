#!/bin/bash
# usage: job.sh NAME ARGS...   runs one training pinned on cores 12,13 and writes NAME.log
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_tdmini
n=$1; shift
taskset -c 12,13 $O/tdmini_v1 train "$@" > $O/$n.log 2>&1
