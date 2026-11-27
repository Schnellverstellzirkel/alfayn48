#!/bin/bash
# architecture agent 2026-11-25: mask 3 (u16 afterstate grid), e_u16 + fringe, luck_cs9, the same 8,192 pairs against the flag-off outs
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; E="G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3"
for r in "75 5839" "76 2353"; do set -- $r; env $E PLAYER_BIN=$A/luck_cs9 runs/player.sh $2 $1 $A/p3_$1.txt $P | tail -1; done
cat $A/p3_75.txt $A/p3_76.txt > $A/p3.txt; python3 runs/luckpair.py $A/pr_off.txt $A/p3.txt
echo "games with another line: $(diff $A/pr_off.txt $A/p3.txt | grep -c '^<') of $(wc -l < $A/pr_off.txt)"
echo "pair3 end $(date +%H:%M)"
