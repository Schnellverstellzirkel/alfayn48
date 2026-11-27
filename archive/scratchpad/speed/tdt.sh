#!/bin/bash
export RAYON_NUM_THREADS=1; T=$(mktemp -d -p /tmp/claude-1000)
for V in "--squares --tiles 2" "--squares --stages 11,12,13 --tiles 1" "--shapes lines,squares,L --ahead2"; do /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_ref2 $T/r 150 9 $V > /dev/null 2>&1; /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_new5 $T/n 150 9 $V > /dev/null 2>&1; cmp -s $T/r $T/n && [ -s $T/r ] && echo "same   OUT bytes: $V" || echo "DIFF   $V"; done; rm -rf $T
