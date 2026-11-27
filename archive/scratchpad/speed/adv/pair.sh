#!/bin/bash
# architecture agent 2026-11-25: paired play from our32512 (5,839 boards), the plain u12 store (solve A's values, 39 MB) in uni8q's place
# against flag off, same binary luck_cs3; 8,192 games = seed 75 on all 5,839 boards + seed 76 on the first 2,353
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin
for r in "75 5839" "76 2353"; do set -- $r
  PLAYER_BIN=$A/luck_cs3 runs/player.sh $2 $1 $A/pr_off_$1.txt $P | tail -1
  G2048_CHAINSTORE=$A/a_u12.cs:1 PLAYER_BIN=$A/luck_cs3 runs/player.sh $2 $1 $A/pr_u12_$1.txt $P | tail -1
  grep -h "G2048_CHAINSTORE:" $A/pr_u12_$1.log | tail -1 | cut -c1-420
done
cat $A/pr_off_75.txt $A/pr_off_76.txt > $A/pr_off.txt; cat $A/pr_u12_75.txt $A/pr_u12_76.txt > $A/pr_u12.txt
wc -l $A/pr_off.txt $A/pr_u12.txt; python3 runs/luckfit.py $A/pr_off.txt --line; python3 runs/luckfit.py $A/pr_u12.txt --line
python3 runs/luckpair.py $A/pr_off.txt $A/pr_u12.txt
echo "pair end $(date +%H:%M)"
