#!/bin/bash
# split/run.sh (tech A, 2026-11-25, coordinator's split-game study): repr_freesolve2 from each legal move of the first parting
# board of the 12 side-A split games of the cross-play (boards.txt, pools from mkpools.py). Pass 1 at floor 2^-20, pass 2 at
# 2^-23, 3 rounds each (bounded-RTDP growth, lambda 1/16), FREE_RMAX 30M, 900 s a solve at most. Output pass*.out: one block a move.
S=/mnt/steamlibrary/g2048math/techA/cross/split
for fl in 20 23; do
  while read -r j sw rw ds sum b rest; do
    set -- $rest
    while [ $# -ge 4 ]; do
      echo "== j $j srcwon $sw recwon $rw board $b move $1 after $2 tag $3 floor $fl"
      timeout 900 bash $S/one.sh $S/$4 $fl 3 2>&1 | grep --line-buffered -E "roots|round [0-9]: R|stop|s [0-9]+ KB|rror|panic"
      shift 4
    done
  done < $S/boards.txt > $S/pass$fl.out 2>&1
done
echo "split done" >> $S/pass23.out
