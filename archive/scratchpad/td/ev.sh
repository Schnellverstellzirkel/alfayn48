#!/bin/bash
# ev.sh TAG LAYOUTFILE RAW GAMES [flags]: reading by the trainer at two tiles ahead from the four-tile dump's boards with a 16384 (the same boards and tiles for every table); writes td/TAG.bin for rails
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; L=$(cat $2); RAW=$3; G=$4; shift 4
target/release/tdlines $S/td/$T.bin 0 102 $L --load $RAW --eval $G --ahead 2 --evalpool $S/dump_v30_a4_min13.bin --evalmin 14 --evalsums "$@" 2>&1 | grep -E "eval|panick" | sed 's/.*tiles ahead: 2048 100.00%, 4096 100.00%, 8192 100.00%, 16384 100.00%, //' | cut -c1-200
