#!/bin/bash
# the third setting of the schedule, small: 2 games per run
cd /home/amipo/workspace/Glass-of-water/g2048; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/himini; mkdir -p $T; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_sched3; A="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead 4 --pcut 1e-2 --carries 0,2048,4096,8192,16384"
run() { th=$1; out=$2; shift 2; RAYON_NUM_THREADS=$th $R 2 9 $A "$@" 2> $T/$out.err > $T/$out; }
run 4 j --near 0.25 --midahead 3 --midpcut 3e-2; run 4 r --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 4 --hipcut 1e-2
run 4 s --nearlo 0.25 --nearhi 0 --midahead 3 --midpcut 3e-2; run 4 u --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 3 --hipcut 3e-2
run 4 w --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 2 --hipcut 1e-2; run 1 y --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 2 --hipcut 1e-2
{ cmp -s $T/j $T/r && [ -s $T/j ] && echo "same   the third setting equal to the command line's" || echo "DIFF 1"; cmp -s $T/s $T/u && echo "same   the third setting equal to the middle = --nearhi 0" || echo "DIFF 2"; cmp -s $T/w $T/y && echo "same   three settings: 1 and 4 threads" || echo "DIFF 3"; cmp -s $T/w $T/j && echo "DIFF 4 (three settings equal two)" || echo "same   three settings differ from two"; grep -a "^sched" $T/w.err | cut -c1-220; } > $T/log
