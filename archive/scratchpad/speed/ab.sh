#!/bin/bash
# A/B on the same pinned cpus, back to back: user CPU seconds and wall for each binary. ab.sh GAMES AHEAD BIN...
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; G=$1; A=$2; shift 2
for b in "$@"; do /usr/bin/time -f "$b: %e s wall, %U s user ($G games, ahead $A, $RAYON_NUM_THREADS threads)" ./$b $G 9 --v 13 --ahead $A --w11 0 --margin 1000 > /dev/null; done
