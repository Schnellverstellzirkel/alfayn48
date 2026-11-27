#!/bin/bash
B=/mnt/steamlibrary/g2048math/tgt_lean/release/blkud; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/frame
one() { echo "== $*"; /usr/bin/time -f '%e s %M KB' $B "$@" --u16 --size2 --profile 2>&1 | grep -E "^G = |live layers|peak|arrangements|rror|panic| s [0-9]+ KB" | head -6; }
for f in row sqEDCB; do
  one 8 $S/real_$f.u64 --grow $S/real_$f.u64 --topmin 11 --smin 30720 --scap 32848 --dup 11
  one 7 $S/half_$f.u64 --grow $S/half_$f.u64 --topmin 10 --target 14 --smin 15360 --scap 16424 --dup 10
  one 6 $S/half_$f.u64 --grow $S/half_$f.u64 --topmin 10 --target 14 --smin 15360 --scap 16424 --dup 10
done
