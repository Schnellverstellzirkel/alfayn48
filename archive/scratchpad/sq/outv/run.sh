#!/bin/bash
# the exit-value lab: G=3 with 3 and 4 fixed tiles, then G=4 with 3
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/outv; B=/mnt/steamlibrary/g2048math/tgt_lean/release/miniout
/usr/bin/time -f '%e s %M KB' $B 3 3 0 5,4,3 0,1,2 > $O/g3k3.txt 2>&1
/usr/bin/time -f '%e s %M KB' $B 3 3 0 6,5,4,3 0,1,2,3 > $O/g3k4.txt 2>&1
# G=4 needs about 4.2 GB: run on its own
echo done > $O/run.done
