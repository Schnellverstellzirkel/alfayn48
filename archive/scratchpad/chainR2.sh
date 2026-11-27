#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q 'cmp32: ' $S/tp7_cmp32.log 2>/dev/null; do sleep 20; done
for s in 11 12 13; do runs/qrun.sh net 1 18 --membound -- bash $S/rec.sh $s 3686 > $S/rec_$s.log 2>&1; done
cat $S/td/master_11.bin $S/td/master_12.bin $S/td/master_13.bin > $S/td/master_all.bin
