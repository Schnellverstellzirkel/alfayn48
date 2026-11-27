#!/bin/bash
# ring1.sh: the ring of solve A's list (every arrangement one move away from a listed state), counted over all states and weighted by data's closure of real arrivals
SQ=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; O=$SQ/../opt3; T=/mnt/steamlibrary/g2048math/tgt_lean/release
/usr/bin/time -f "%e s %M KB" $T/blkud 8 $O/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --ringout $SQ/ring/ring1.bin --ringclos $SQ/slope/closm_uallf34_adv.bin 2>&1 | grep -vE "^   family"
date +%H:%M > $SQ/ring/ring1.done
