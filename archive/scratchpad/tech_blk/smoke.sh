#!/bin/bash
# techniques agent A, 2026-11-21: block line smoke round on the first 100 entries of the 2048-build pool, seed 31, +3072, CPU path.
# off (same play as cur_100?), --tblock at 1%, then the leaf bonus at 1% of the mean best score that the --tblock run prints.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_blk; F=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_blk
runs/player.sh 100 31 $D/s_off.out $F/first100.bin --pstop 3072 --blockstat > $D/s_off.txt 2>&1
python3 -c "
a=[l.split() for l in open('$F/cur_100.out')]; b=[l.split() for l in open('$D/s_off.out')]
print('off against cur_100:', 'same bytes' if a==b else 'play same' if all(x[:4]==y[:4] and x[-1]==y[-1] for x,y in zip(a,b)) else 'PLAY DIFFERS')"
runs/player.sh 100 31 $D/s_tb1.out $F/first100.bin --pstop 3072 --blockstat --tblock 28672:30720:0.01 > $D/s_tb1.txt 2>&1
Q=$(grep -h "tblock" $D/s_tb1.txt $D/s_tb1.log 2>/dev/null | grep -o "mean best score [0-9]*" | head -1 | grep -o "[0-9]*$"); echo "mean best score $Q"
B=$(python3 -c "print(round(0.01*$Q,1))")
G2048_LEAFBLK=$B:28672:30720 runs/player.sh 100 31 $D/s_lb1.out $F/first100.bin --pstop 3072 --blockstat > $D/s_lb1.txt 2>&1
for a in off tb1 lb1; do echo "== $a"; grep -h -E "blockstat|tblock|32768 " $D/s_$a.txt | grep -v "^luck | /" | head -4; grep -h "plain count" $D/s_$a.txt | tail -1; done
