#!/bin/bash
# test1.sh: the per-layer exit loop with a flat stub must give the bytes of the flat --outv solve (st12i, tile sums 28416 and up)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/exl; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
ARGS="6 $M/st12i/arr.bin --arrin $M/st12i/arr.bin --smin 28416 --target 12 --scap 29184 --dup 8 --hcap 80 --u16 --eps 0.0002 --vsum"
rm -rf $S/mA $S/mB $S/mC; printf "0 99999 0.9\n" > $S/bands.txt
echo "== A: --outv 0.9"; /usr/bin/time -f "%e s %M KB" $T/blkud $ARGS --outv 0.9 --maskout $S/mA --probe $S/probe.bin $S/pA.txt 2>&1 | grep -vE "^   family|tile sum [0-9]+, "
echo "== B: --outv 0 --exitval flat:0.9"; BLKUD_EXITLOG=1 /usr/bin/time -f "%e s %M KB" $T/blkud $ARGS --outv 0 --exitval flat:0.9 --maskout $S/mB --probe $S/probe.bin $S/pB.txt 2>&1 | grep -vE "^   family|tile sum [0-9]+, " > $S/B.txt; grep -vE "^exits at" $S/B.txt; grep -E "^exits at tile sum 28416" $S/B.txt
echo "== C: --outv 0 --exitval sums:bands"; /usr/bin/time -f "%e s %M KB" $T/blkud $ARGS --outv 0 --exitval sums:$S/bands.txt --maskout $S/mC --probe $S/probe.bin $S/pC.txt 2>&1 | grep -vE "^   family|tile sum [0-9]+, "
echo "== bytes"; cmp $S/pA.txt $S/pB.txt && echo "probes A = B"; cmp $S/pA.txt $S/pC.txt && echo "probes A = C"; diff -r $S/mA $S/mB && echo "masks A = B"; diff -r $S/mA $S/mC && echo "masks A = C"; du -sh $S/mA; find $S/mA -type f | wc -l
date +%H:%M > $S/test1.done
