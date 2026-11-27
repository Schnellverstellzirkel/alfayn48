#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for a in "base_p30 " "ts1024_60 --tsteer 1024:2048:60" "ts1024_200 --tsteer 1024:2048:200"; do set -- $a; n=$1; shift
  POOL=$S/tech_p30720.bin $S/tech_run.sh $S/tech_luck_corner $n 1000 7 "$@"; done
