#!/bin/bash
# resolve.sh NAME C G ARGS...: re-solve a live table on its own list with list exits worth C, then compare its sets with the live table's on the census boards
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
n=$1; c=$2; g=$3; shift 3; ROOT=/mnt/steamlibrary/g2048math/lean_exits; [ "$n" = uni6x ] && ROOT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/lean_exits; O=$ROOT/${n}_c$c; mkdir -p $O
echo "== $n exits worth $c"; /usr/bin/time -f "%e s %M KB" $T/blkud $g $M/$n/arr.bin --arrin $M/$n/arr.bin "$@" --u16 --outv $c --eps 0.0002 --maskout $O 2>&1 | grep -E "^G = |rror|panic| s [0-9]+ KB|states solved|wrote"
du -sh $O; $T/exitvis cmpmask $M/$n $O $S/exitadj_$n.bin 12000 $S/disjoint_${n}_c$c.bin; TR=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000; $T/exitvis bdconv $S/disjoint_${n}_c$c.bin -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr
echo "$n $c $(date +%H:%M)" > $S/resolve_${n}_c$c.done
