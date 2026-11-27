#!/bin/bash
# architecture agent 2026-11-25 (coordinator 02:20): G2048_CSMASK=1 on luck_cs4. (1) flag off = luck_cs3's bytes; mask check on the 1,000
# fidelity games (u12, u16, f32 stores): how often the store's allowed set equals uni8q's; (2) paired play seeds 75 + 76, u12 mask against flag off
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_cs4
$A/chainstore build $A/a_u16.cs "$A/akeep_L{L}.bin" "$A/none_{L}.bin" --code u16 --d 8 | tail -1 | cut -c1-200
PLAYER_BIN=$B runs/player.sh 1000 73 $A/mk_off.txt $P | tail -1
cmp $A/rc_off.txt $A/mk_off.txt && echo "flag off: same bytes as luck_cs3" || { echo "flag off DIFFERS from luck_cs3"; exit 1; }
for c in u12 u16 f32; do G2048_CHAINSTORE=$A/a_$c.cs:1 G2048_CSMASK=1 G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$B runs/player.sh 1000 73 $A/mk_$c.txt $P | tail -1
  cmp $A/rc_off.txt $A/mk_$c.txt && echo "mask check $c: same bytes as flag off"; grep -h "G2048_CHAINSTORE mask\|G2048_CSMASK" $A/mk_$c.log | cut -c1-520; done
echo "==== pair $(date +%H:%M)"
for r in "75 5839" "76 2353"; do set -- $r
  G2048_CHAINSTORE=$A/a_u12.cs:1 G2048_CSMASK=1 PLAYER_BIN=$B runs/player.sh $2 $1 $A/pm_u12_$1.txt $P | tail -1
  grep -h "G2048_CHAINSTORE mask" $A/pm_u12_$1.log | cut -c1-300; done
cat $A/pm_u12_75.txt $A/pm_u12_76.txt > $A/pm_u12.txt; python3 runs/luckfit.py $A/pm_u12.txt --line
python3 runs/luckpair.py $A/pr_off.txt $A/pm_u12.txt
echo "mask end $(date +%H:%M)"
