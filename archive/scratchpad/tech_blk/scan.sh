#!/bin/bash
# leaf-bonus dose scan, 100 entries of the 2048-build pool, seed 31, +3072, window 28672:30720; B as a share of the mean best score 182,882
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_blk; F=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_blk
for p in 2 5 10 25; do B=$(python3 -c "print(round(182882*$p/100))")
  G2048_LEAFBLK=$B:28672:30720 runs/player.sh 100 31 $D/sc$p.out $F/first100.bin --pstop 3072 --blockstat > $D/sc$p.txt 2>&1
  echo "== B $p% ($B): $(grep -h blockstat $D/sc$p.log | grep -o '[0-9]*% [0-9]*%$') (block share at 28672 and 30720) | $(grep -h 'plain count' $D/sc$p.txt | tail -1 | cut -c1-80)"
  python3 runs/luckfit.py $D/s_off.out --pair $D/sc$p.out 2>&1 | tail -1
  python3 -c "
a=[l.split()[:4] for l in open('$F/cur_100.out')]; b=[l.split()[:4] for l in open('$D/sc$p.out')]; print('games with other play than off:', sum(x!=y for x,y in zip(a,b)))"
done
