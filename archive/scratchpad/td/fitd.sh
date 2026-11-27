#!/bin/bash
# fitd.sh TAG PASSES LABELS [flags]: the nine-stage table by tile sum (temporal differences, 800,000 games) corrected by a fit of the differences between the moves of one board to the big network's values
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; P=$2; L=$3; shift 3
target/release/tdlines $S/td/fitd_$T.bin 0 7 --shapes lines,squares,L,T,S --stages 11,12,13,14 --sums 24576,28672,30720,31744 --big L5@3,P5@3,L5@4,P5@4,L5@5,P5@5,L5@6,P5@6,L5@7,P5@7,L5@8,P5@8 --load $S/td/g9_800k_raw.bin --freeze 3 --fit $L --fitlevel 0 --rounds $P "$@" 2>&1 | grep -E "fit|panick" | cut -c1-330
