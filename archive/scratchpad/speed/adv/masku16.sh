#!/bin/bash
# architecture agent 2026-11-25: the u16 store in mask mode, same paired test (seeds 75 + 76 against the flag-off outs)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_cs4
for r in "75 5839" "76 2353"; do set -- $r
  G2048_CHAINSTORE=$A/a_u16.cs:1 G2048_CSMASK=1 PLAYER_BIN=$B runs/player.sh $2 $1 $A/pm_u16_$1.txt $P | tail -1; done
cat $A/pm_u16_75.txt $A/pm_u16_76.txt > $A/pm_u16.txt; python3 runs/luckpair.py $A/pr_off.txt $A/pm_u16.txt
echo "masku16 end $(date +%H:%M)"
