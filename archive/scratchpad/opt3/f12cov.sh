#!/bin/bash
# data agent 2026-11-26 05:00: cost of widening the last-stage exact list to the stop boards that lack an exact value (iteration I), by
# policy reach and by expansion reach (deviations included); repr_stopcov.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; I=$1
SP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
for m in "" --byexp; do echo "=== $m"; /usr/bin/time -f "%e s %M KB" target/release/repr_stopcov $S/exact/r4_late.u64,$SP/traces3.bin --smin 31744 --min 10 --dup 11 --gsteps 0:6,32256:8 --miss $S/f12pi/it${I}_stopmiss.bin --cover 0.5,0.9,0.99 $m 2>&1 | cut -c1-400; done
