#!/bin/bash
# test2.sh: the pipe path with a flat valuer process must give the bytes of test1's --outv 0.9 solve
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/exl; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
ARGS="6 $M/st12i/arr.bin --arrin $M/st12i/arr.bin --smin 28416 --target 12 --scap 29184 --dup 8 --hcap 80 --u16 --eps 0.0002 --vsum"
rm -rf $S/mD; echo "== D: --outv 0 --exitval pipe:flatpipe 0.9"; /usr/bin/time -f "%e s %M KB" $T/blkud $ARGS --outv 0 --exitval "pipe:python3 $S/flatpipe.py 0.9" --maskout $S/mD --probe $S/probe.bin $S/pD.txt 2>&1 | grep -vE "^   family|tile sum [0-9]+, "
cmp $S/pA.txt $S/pD.txt && echo "probes A = D"; diff -r $S/mA $S/mD && echo "masks A = D"; date +%H:%M > $S/test2.done
