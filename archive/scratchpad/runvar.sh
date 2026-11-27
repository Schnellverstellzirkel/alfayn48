#!/bin/bash
# runvar.sh TAG : W1 x3, W3 x3, W2 x1 for the binaries of target_opt/TAG/release
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
B=/home/amipo/workspace/Glass-of-water/g2048/target_opt/$1/release
for r in a b c; do $S/meas.sh $B $1 w1$r; done
for r in a b c; do $S/meas.sh $B $1 w3$r; done
$S/meas.sh $B $1 w2
