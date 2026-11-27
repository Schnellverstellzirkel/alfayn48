#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
while pgrep -f "$S/q6.sh" >/dev/null; do sleep 2; done
echo "### W2 again with V0 (noise check)"; date
$S/meas.sh $T/v0/release v0rep w2 | grep -v '^   '
date; echo "### q7 done"
