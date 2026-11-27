#!/bin/bash
# fit5.sh TAG PASSES LABELS [flags]: the five-stage table (L5 and P5 in the stages of the 8192 and of the 16384) fitted to the big network's values; earlier stages frozen
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; P=$2; L=$3; shift 3
target/release/tdlines $S/td/fit_$T.bin 0 7 --shapes lines,squares,L,T,S --stages 11,12,13,14 --big L5@3,P5@3,L5@4,P5@4 --load $S/td/g5st_tr_raw.bin --freeze 3 --fit $L --rounds $P "$@" 2>&1 | grep -E "fit|panick|written" | cut -c1-330
