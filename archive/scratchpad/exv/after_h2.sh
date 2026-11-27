#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/exv/spawn_h3.f32 ] || grep -qE "Traceback|Error|Killed|failed" $S/exv/run_h2.log; do sleep 20; done
[ -s $S/exv/spawn_h3.f32 ] || exit 1
cd /home/amipo/workspace/Glass-of-water/g2048; runs/qrun.sh net 1 4 --value 66 --est 900 -- python3 $S/exv/fit2.py $S/exv > $S/exv/fit2.log 2>&1
