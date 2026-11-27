#!/bin/bash
# reachability check: --tblock with FRAC 10 (any legal move) and the leaf bonus at B = 1e6 (far above any value), 20 entries
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_blk; F=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_blk
python3 -c "d=open('$F/first100.bin','rb').read(); open('$D/first20.bin','wb').write(d[:160])"
runs/player.sh 20 31 $D/r_tb.out $D/first20.bin --pstop 3072 --blockstat --tblock 28672:30720:10 > $D/r_tb.txt 2>&1
G2048_LEAFBLK=1000000:28672:30720 runs/player.sh 20 31 $D/r_lb.out $D/first20.bin --pstop 3072 --blockstat > $D/r_lb.txt 2>&1
G2048_LEAFBLK=1000000:0:99999 runs/player.sh 20 31 $D/r_lball.out $D/first20.bin --pstop 3072 --blockstat > $D/r_lball.txt 2>&1
head -c 1520 $D/s_off.out > /dev/null
for a in r_tb r_lb r_lball; do echo "== $a"; grep -h -E "blockstat|tblock" $D/$a.log; grep -h "plain count" $D/$a.txt | tail -1;
  python3 -c "
a=[l.split()[:4] for l in open('$D/s_off.out')][:20]; b=[l.split()[:4] for l in open('$D/$a.out')]
print('games with other play than off:', sum(x!=y for x,y in zip(a,b)))"; done
