#!/bin/bash
# architecture agent 2026-11-25 (coordinator 02:30): G2048_CSMASK=2 on luck_cs5 (a move with children not all held stays allowed), u16 store
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_cs5
PLAYER_BIN=$B runs/player.sh 1000 73 $A/m2_off.txt $P | tail -1
cmp $A/rc_off.txt $A/m2_off.txt && echo "flag off: same bytes as luck_cs3" || { echo "flag off DIFFERS from luck_cs3"; exit 1; }
G2048_CHAINSTORE=$A/a_u16.cs:1 G2048_CSMASK=2 G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$B runs/player.sh 1000 73 $A/m2_u16.txt $P | tail -1
cmp $A/rc_off.txt $A/m2_u16.txt && echo "mask 2 check u16: same bytes as flag off"; grep -h "G2048_CHAINSTORE mask\|G2048_CSMASK" $A/m2_u16.log | cut -c1-560
G2048_CHAINSTORE=$A/a_u16.cs:1 G2048_CSMASK=1 PLAYER_BIN=$B runs/player.sh 2353 76 $A/m1c5_u16_76.txt $P | tail -1
cmp $A/pm_u16_76.txt $A/m1c5_u16_76.txt && echo "mask 1 play on luck_cs5: same bytes as luck_cs4"
echo "==== pair $(date +%H:%M)"
for r in "75 5839" "76 2353"; do set -- $r
  G2048_CHAINSTORE=$A/a_u16.cs:1 G2048_CSMASK=2 PLAYER_BIN=$B runs/player.sh $2 $1 $A/pm2_u16_$1.txt $P | tail -1
  grep -h "G2048_CHAINSTORE mask" $A/pm2_u16_$1.log | cut -c1-300; done
cat $A/pm2_u16_75.txt $A/pm2_u16_76.txt > $A/pm2_u16.txt; python3 runs/luckpair.py $A/pr_off.txt $A/pm2_u16.txt
echo "mask2 end $(date +%H:%M)"
