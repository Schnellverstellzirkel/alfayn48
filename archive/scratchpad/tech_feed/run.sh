#!/bin/bash
# techniques agent A, 2026-11-21: --tfeed 28672:31744:100 ("refill the far edge") against the whole player, from the 2048-build entries
# of r4_s30009-17, both arms with the same binary and seed, to a tile-sum gain of 3072 (the 2048 and 1024 builds). Chunks of 500 boards;
# a pooled paired reading after every chunk (B - A = feed minus base).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_feed
for c in 0 1 2 3 4 5 6 7; do
  python3 -c "
d=open('$D/pool28672.bin','rb').read(); a=$c*500*8; b=min(len(d),a+500*8)
open('$D/chunk$c.bin','wb').write(d[a:b]); print((b-a)//8)" > $D/n$c.txt
  N=$(cat $D/n$c.txt); [ "$N" -gt 0 ] || break
  runs/player.sh $N 31 $D/base$c.out $D/chunk$c.bin --pstop 3072 > $D/base$c.txt 2>&1
  runs/player.sh $N 31 $D/feed$c.out $D/chunk$c.bin --pstop 3072 --tfeed 28672:31744:100 > $D/feed$c.txt 2>&1
  grep -h "tfeed" $D/feed$c.log | tail -1
  B=$(ls $D/base[0-9].out | sort); F=$(for f in $B; do echo ${f/base/feed}; done)
  echo "after chunk $c: $(python3 runs/luckfit.py $B --pair $F 2>&1 | tail -1)"
done
echo "feed: done"
